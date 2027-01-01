use crate::error::{Error, Result};
use crate::issues::IssueCatalog;
use crate::store::Store;
use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};
use std::path::{Path, PathBuf};

pub const DEFAULT_MODEL_NAME: &str = "intfloat/multilingual-e5-base";
pub const DEFAULT_MODEL_DIM: usize = 768;
pub const RUNTIME_VERSION: &str = "fastembed/8";

pub struct Embedder {
    model: TextEmbedding,
    cache_dir: PathBuf,
}

impl Embedder {
    pub fn load(cache_dir: impl AsRef<Path>, allow_download: bool) -> Result<Self> {
        let cache_dir = cache_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&cache_dir)?;
        if !allow_download && !cache_looks_populated(&cache_dir) {
            return Err(Error::msg(format!(
                "embedding model cache is empty at {}; run `olk sync` first",
                cache_dir.display()
            )));
        }
        let model = TextEmbedding::try_new(
            TextInitOptions::new(EmbeddingModel::MultilingualE5Base)
                .with_cache_dir(cache_dir.clone())
                .with_show_download_progress(true),
        )
        .map_err(|e| Error::msg(format!("failed to load embedding model: {e}")))?;
        Ok(Self { model, cache_dir })
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn embed_query(&self, text: &str) -> Result<Vec<f32>> {
        let mut vectors = self
            .model
            .query_embed(vec![text], None)
            .map_err(|e| Error::msg(format!("query embedding failed: {e}")))?;
        vectors
            .pop()
            .ok_or_else(|| Error::msg("query embedding returned no vector"))
    }

    pub fn embed_passages(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        self.model
            .passage_embed(texts, Some(16))
            .map_err(|e| Error::msg(format!("passage embedding failed: {e}")))
    }
}

pub struct VectorRuntime {
    pub embedder: Embedder,
    pub provisions: Vec<(i64, Vec<f32>)>,
    pub issues: Vec<(String, Vec<f32>)>,
}

impl VectorRuntime {
    pub fn load(store: &Store, cache_dir: impl AsRef<Path>) -> Result<Self> {
        let embedder = Embedder::load(cache_dir, false)?;
        let provisions = store.load_provision_vectors()?;
        let issues = store.load_issue_vectors()?;
        if provisions.is_empty() {
            return Err(Error::msg(
                "no provision vectors in the database; run `olk sync` first",
            ));
        }
        Ok(Self {
            embedder,
            provisions,
            issues,
        })
    }
}

pub fn index_embeddings(
    store: &mut Store,
    issues: Option<&IssueCatalog>,
    cache_dir: impl AsRef<Path>,
) -> Result<()> {
    let embedder = Embedder::load(cache_dir, true)?;
    let model_id =
        store.upsert_embedding_model(DEFAULT_MODEL_NAME, RUNTIME_VERSION, DEFAULT_MODEL_DIM)?;

    let corpus = store.load_search_corpus(None)?;
    let texts: Vec<String> = corpus
        .iter()
        .map(|p| match &p.caption {
            Some(caption) if !caption.is_empty() => format!("{caption}\n{}", p.text),
            _ => p.text.clone(),
        })
        .collect();
    let vectors = embedder.embed_passages(&texts)?;
    if vectors.len() != corpus.len() {
        return Err(Error::msg("provision embedding count mismatch"));
    }
    store.replace_provision_vectors(
        model_id,
        corpus
            .iter()
            .zip(vectors.iter())
            .map(|(p, v)| (p.id, v.as_slice())),
    )?;

    if let Some(catalog) = issues {
        let issue_texts: Vec<String> = catalog.issues.iter().map(issue_passage).collect();
        let issue_vectors = embedder.embed_passages(&issue_texts)?;
        if issue_vectors.len() != catalog.issues.len() {
            return Err(Error::msg("issue embedding count mismatch"));
        }
        store.replace_issue_vectors(
            model_id,
            catalog
                .issues
                .iter()
                .zip(issue_texts.iter())
                .zip(issue_vectors.iter())
                .map(|((issue, text), vector)| {
                    (issue.id.as_str(), text.as_str(), vector.as_slice())
                }),
        )?;
    }
    Ok(())
}

pub fn issue_passage(issue: &crate::issues::IssueRecord) -> String {
    let mut parts = vec![issue.title.clone(), issue.summary.clone()];
    parts.extend(issue.triggers.iter().cloned());
    parts.join("\n")
}

fn cache_looks_populated(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|entries| entries.filter_map(|e| e.ok()).next().is_some())
        .unwrap_or(false)
}
