use crate::error::{Error, Result};
use crate::model::{IngestBatch, ShowProvision, ShowResponse};
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Store {
    conn: Connection,
    db_path: PathBuf,
    raw_dir: PathBuf,
}

#[derive(Clone, Debug)]
pub struct StoredProvision {
    pub id: i64,
    pub law_id: String,
    pub law_revision_id: String,
    pub path: String,
    pub level: String,
    pub caption: Option<String>,
    pub text: String,
    pub law_title: String,
    pub source_url: String,
    pub amendment_enforcement_date: Option<String>,
    pub source_updated_at: Option<String>,
    pub content_sha256: String,
}

impl Store {
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self> {
        let db_path = db_path.as_ref().to_path_buf();
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let raw_dir = db_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("raw");
        fs::create_dir_all(&raw_dir)?;
        let conn = Connection::open(&db_path)?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        let store = Self {
            conn,
            db_path,
            raw_dir,
        };
        store.migrate()?;
        Ok(store)
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS source_documents (
                id INTEGER PRIMARY KEY,
                source_id TEXT NOT NULL,
                request_url TEXT NOT NULL,
                fetched_at TEXT NOT NULL,
                source_updated_at TEXT,
                content_sha256 TEXT NOT NULL,
                media_type TEXT NOT NULL,
                raw_path TEXT NOT NULL,
                parser_version TEXT NOT NULL,
                jurisdiction TEXT NOT NULL,
                reuse_policy TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS law_revisions (
                law_id TEXT NOT NULL,
                law_revision_id TEXT NOT NULL,
                law_title TEXT NOT NULL,
                law_num TEXT,
                promulgation_date TEXT,
                amendment_enforcement_date TEXT,
                source_updated_at TEXT,
                as_of TEXT,
                source_document_id INTEGER NOT NULL REFERENCES source_documents(id),
                PRIMARY KEY (law_id, law_revision_id)
            );

            CREATE TABLE IF NOT EXISTS provisions (
                id INTEGER PRIMARY KEY,
                law_id TEXT NOT NULL,
                law_revision_id TEXT NOT NULL,
                path TEXT NOT NULL,
                level TEXT NOT NULL,
                caption TEXT,
                text TEXT NOT NULL,
                UNIQUE (law_id, law_revision_id, path)
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS provision_fts USING fts5(
                body,
                caption,
                law_title,
                tokenize = 'trigram'
            );

            CREATE TABLE IF NOT EXISTS embedding_models (
                id INTEGER PRIMARY KEY,
                model_name TEXT NOT NULL,
                runtime_version TEXT NOT NULL,
                dim INTEGER NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS provision_vectors (
                provision_id INTEGER PRIMARY KEY,
                model_id INTEGER NOT NULL REFERENCES embedding_models(id),
                embedding BLOB NOT NULL
            );

            CREATE TABLE IF NOT EXISTS issue_vectors (
                issue_id TEXT PRIMARY KEY,
                model_id INTEGER NOT NULL REFERENCES embedding_models(id),
                text_sha256 TEXT NOT NULL,
                embedding BLOB NOT NULL
            );

            CREATE TABLE IF NOT EXISTS provision_edges (
                law_id TEXT NOT NULL,
                law_revision_id TEXT NOT NULL,
                from_path TEXT NOT NULL,
                to_path TEXT NOT NULL,
                kind TEXT NOT NULL,
                PRIMARY KEY (law_id, law_revision_id, from_path, to_path, kind)
            );
            "#,
        )?;
        Ok(())
    }

    pub fn ingest(&mut self, batch: &IngestBatch) -> Result<()> {
        let hash = hex_sha256(&batch.source.raw_xml);
        if hash != batch.source.content_sha256 {
            return Err(Error::msg("content hash does not match raw XML bytes"));
        }
        let raw_path = self
            .raw_dir
            .join(format!("{}.xml", batch.revision.law_revision_id));
        fs::write(&raw_path, &batch.source.raw_xml)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM provision_fts WHERE rowid IN (
                SELECT id FROM provisions WHERE law_id = ?1 AND law_revision_id = ?2
            )",
            params![batch.revision.law_id, batch.revision.law_revision_id],
        )?;
        tx.execute(
            "DELETE FROM provision_vectors WHERE provision_id IN (
                SELECT id FROM provisions WHERE law_id = ?1 AND law_revision_id = ?2
            )",
            params![batch.revision.law_id, batch.revision.law_revision_id],
        )?;
        tx.execute(
            "DELETE FROM provisions WHERE law_id = ?1 AND law_revision_id = ?2",
            params![batch.revision.law_id, batch.revision.law_revision_id],
        )?;
        tx.execute(
            "DELETE FROM provision_edges WHERE law_id = ?1 AND law_revision_id = ?2",
            params![batch.revision.law_id, batch.revision.law_revision_id],
        )?;

        tx.execute(
            "INSERT INTO source_documents (
                source_id, request_url, fetched_at, source_updated_at, content_sha256,
                media_type, raw_path, parser_version, jurisdiction, reuse_policy
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                batch.source.source_id,
                batch.source.request_url,
                batch.source.fetched_at,
                batch.source.source_updated_at,
                batch.source.content_sha256,
                batch.source.media_type,
                raw_path.to_string_lossy(),
                batch.source.parser_version,
                batch.source.jurisdiction,
                batch.source.reuse_policy,
            ],
        )?;
        let source_document_id = tx.last_insert_rowid();
        tx.execute(
            "INSERT OR REPLACE INTO law_revisions (
                law_id, law_revision_id, law_title, law_num, promulgation_date,
                amendment_enforcement_date, source_updated_at, as_of, source_document_id
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                batch.revision.law_id,
                batch.revision.law_revision_id,
                batch.revision.law_title,
                batch.revision.law_num,
                batch.revision.promulgation_date,
                batch.revision.amendment_enforcement_date,
                batch.revision.source_updated_at,
                batch.revision.as_of,
                source_document_id,
            ],
        )?;

        for provision in &batch.provisions {
            tx.execute(
                "INSERT INTO provisions (law_id, law_revision_id, path, level, caption, text)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    provision.law_id,
                    provision.law_revision_id,
                    provision.path,
                    provision.level,
                    provision.caption,
                    provision.text,
                ],
            )?;
            let id = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO provision_fts (rowid, body, caption, law_title)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    id,
                    provision.text,
                    provision.caption.clone().unwrap_or_default(),
                    batch.revision.law_title,
                ],
            )?;
        }
        for edge in &batch.references {
            tx.execute(
                "INSERT OR IGNORE INTO provision_edges
                 (law_id, law_revision_id, from_path, to_path, kind)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    edge.law_id,
                    edge.law_revision_id,
                    edge.from_path,
                    edge.to_path,
                    edge.kind
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn load_reference_edges(
        &self,
        law_id: &str,
        law_revision_id: &str,
    ) -> Result<Vec<crate::model::ReferenceEdge>> {
        let mut stmt = self.conn.prepare(
            "SELECT law_id, law_revision_id, from_path, to_path, kind
             FROM provision_edges
             WHERE law_id = ?1 AND law_revision_id = ?2",
        )?;
        let rows = stmt.query_map(params![law_id, law_revision_id], |row| {
            Ok(crate::model::ReferenceEdge {
                law_id: row.get(0)?,
                law_revision_id: row.get(1)?,
                from_path: row.get(2)?,
                to_path: row.get(3)?,
                kind: row.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn latest_revision_id(&self, law_id: &str, as_of: Option<&str>) -> Result<Option<String>> {
        if let Some(as_of) = as_of {
            let found: Option<String> = self
                .conn
                .query_row(
                    "SELECT law_revision_id FROM law_revisions
                     WHERE law_id = ?1
                       AND (amendment_enforcement_date IS NULL OR amendment_enforcement_date <= ?2)
                     ORDER BY amendment_enforcement_date DESC, law_revision_id DESC
                     LIMIT 1",
                    params![law_id, as_of],
                    |row| row.get(0),
                )
                .optional()?;
            if found.is_some() {
                return Ok(found);
            }
        }
        let found = self
            .conn
            .query_row(
                "SELECT law_revision_id FROM law_revisions
                 WHERE law_id = ?1
                 ORDER BY amendment_enforcement_date DESC, law_revision_id DESC
                 LIMIT 1",
                params![law_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(found)
    }

    pub fn list_law_ids(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT law_id FROM law_revisions ORDER BY law_id")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn load_search_corpus(&self, as_of: Option<&str>) -> Result<Vec<StoredProvision>> {
        let mut out = Vec::new();
        for law_id in self.list_law_ids()? {
            let Some(revision_id) = self.latest_revision_id(&law_id, as_of)? else {
                continue;
            };
            out.extend(self.load_revision_provisions(&law_id, &revision_id)?);
        }
        Ok(out)
    }

    fn load_revision_provisions(
        &self,
        law_id: &str,
        revision_id: &str,
    ) -> Result<Vec<StoredProvision>> {
        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.law_id, p.law_revision_id, p.path, p.level, p.caption, p.text,
                    r.law_title, d.request_url, r.amendment_enforcement_date, r.source_updated_at,
                    d.content_sha256
             FROM provisions p
             JOIN law_revisions r
               ON r.law_id = p.law_id AND r.law_revision_id = p.law_revision_id
             JOIN source_documents d ON d.id = r.source_document_id
             WHERE p.law_id = ?1 AND p.law_revision_id = ?2
             ORDER BY p.path",
        )?;
        let rows = stmt.query_map(params![law_id, revision_id], |row| {
            Ok(StoredProvision {
                id: row.get(0)?,
                law_id: row.get(1)?,
                law_revision_id: row.get(2)?,
                path: row.get(3)?,
                level: row.get(4)?,
                caption: row.get(5)?,
                text: row.get(6)?,
                law_title: row.get(7)?,
                source_url: row.get(8)?,
                amendment_enforcement_date: row.get(9)?,
                source_updated_at: row.get(10)?,
                content_sha256: row.get(11)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn fts_scores(&self, match_query: &str, as_of: Option<&str>) -> Result<Vec<(i64, f32)>> {
        let corpus = self.load_search_corpus(as_of)?;
        let allowed: std::collections::HashSet<i64> = corpus.iter().map(|p| p.id).collect();
        let mut stmt = self.conn.prepare(
            "SELECT rowid, bm25(provision_fts) FROM provision_fts
             WHERE provision_fts MATCH ?1
             ORDER BY bm25(provision_fts)
             LIMIT 500",
        )?;
        let rows = stmt.query_map(params![match_query], |row| {
            let id: i64 = row.get(0)?;
            let rank: f64 = row.get(1)?;
            Ok((id, rank as f32))
        });
        let mut out = Vec::new();
        match rows {
            Ok(rows) => {
                for row in rows {
                    let (id, rank) = row?;
                    if allowed.contains(&id) {
                        // bm25 is lower-is-better; invert into a positive score.
                        out.push((id, 1.0 / (1.0 + rank.abs())));
                    }
                }
            }
            Err(_) => return Ok(Vec::new()),
        }
        Ok(out)
    }

    pub fn show(
        &self,
        law_id: &str,
        path: Option<&str>,
        as_of: Option<&str>,
    ) -> Result<ShowResponse> {
        let revision_id = self
            .latest_revision_id(law_id, as_of)?
            .ok_or_else(|| Error::msg(format!("law {law_id} is not in the local store")))?;
        let provisions = self.load_revision_provisions(law_id, &revision_id)?;
        if provisions.is_empty() {
            return Err(Error::msg(format!("law {law_id} has no stored provisions")));
        }
        let law_title = provisions[0].law_title.clone();
        let law_revision_id = provisions[0].law_revision_id.clone();
        let amendment_enforcement_date = provisions[0].amendment_enforcement_date.clone();
        let source_url = provisions[0].source_url.clone();
        let content_sha256 = provisions[0].content_sha256.clone();
        let fetched_at: String = self.conn.query_row(
            "SELECT d.fetched_at
             FROM law_revisions r
             JOIN source_documents d ON d.id = r.source_document_id
             WHERE r.law_id = ?1 AND r.law_revision_id = ?2",
            params![law_id, revision_id],
            |row| row.get(0),
        )?;
        let selected: Vec<ShowProvision> = provisions
            .into_iter()
            .filter(|p| match path {
                Some(want) => p.path == want || p.path.starts_with(&format!("{want}/")),
                None => p.level == "paragraph",
            })
            .map(|p| ShowProvision {
                path: p.path,
                level: p.level,
                caption: p.caption,
                text: p.text,
            })
            .collect();
        if selected.is_empty() {
            return Err(Error::msg(format!(
                "path {} was not found in {law_id}",
                path.unwrap_or("")
            )));
        }
        Ok(ShowResponse {
            law_id: law_id.to_string(),
            law_title,
            law_revision_id,
            amendment_enforcement_date,
            source_url,
            content_sha256,
            fetched_at,
            provisions: selected,
        })
    }

    pub fn upsert_embedding_model(
        &self,
        model_name: &str,
        runtime_version: &str,
        dim: usize,
    ) -> Result<i64> {
        if let Some(id) = self
            .conn
            .query_row(
                "SELECT id FROM embedding_models
                 WHERE model_name = ?1 AND runtime_version = ?2 AND dim = ?3
                 ORDER BY id DESC LIMIT 1",
                params![model_name, runtime_version, dim as i64],
                |row| row.get(0),
            )
            .optional()?
        {
            return Ok(id);
        }
        self.conn.execute(
            "INSERT INTO embedding_models (model_name, runtime_version, dim, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![model_name, runtime_version, dim as i64, chrono_like_now()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn replace_provision_vectors<'a>(
        &mut self,
        model_id: i64,
        rows: impl Iterator<Item = (i64, &'a [f32])>,
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM provision_vectors", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO provision_vectors (provision_id, model_id, embedding)
                 VALUES (?1, ?2, ?3)",
            )?;
            for (id, vector) in rows {
                stmt.execute(params![id, model_id, crate::vector::encode_f32(vector)])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn replace_issue_vectors<'a>(
        &mut self,
        model_id: i64,
        rows: impl Iterator<Item = (&'a str, &'a str, &'a [f32])>,
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM issue_vectors", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO issue_vectors (issue_id, model_id, text_sha256, embedding)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;
            for (issue_id, text, vector) in rows {
                stmt.execute(params![
                    issue_id,
                    model_id,
                    hex_sha256(text.as_bytes()),
                    crate::vector::encode_f32(vector)
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn current_embedding_model_name(&self) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT m.model_name
                 FROM provision_vectors v
                 JOIN embedding_models m ON m.id = v.model_id
                 LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn load_provision_vectors(&self) -> Result<Vec<(i64, Vec<f32>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT provision_id, embedding FROM provision_vectors")?;
        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            let blob: Vec<u8> = row.get(1)?;
            Ok((id, crate::vector::decode_f32(&blob)))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn load_issue_vectors(&self) -> Result<Vec<(String, Vec<f32>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT issue_id, embedding FROM issue_vectors")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            let blob: Vec<u8> = row.get(1)?;
            Ok((id, crate::vector::decode_f32(&blob)))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}

fn chrono_like_now() -> String {
    // Retrieval timestamps elsewhere are RFC 3339; this local index timestamp
    // only needs to be monotonic enough for provenance of a rebuild.
    format!("{:?}", std::time::SystemTime::now())
}

pub fn hex_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}
