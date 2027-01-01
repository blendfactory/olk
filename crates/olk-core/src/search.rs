use crate::embed::VectorRuntime;
use crate::error::Result;
use crate::issues::{role_weight, IssueCatalog};
use crate::model::{SearchHit, SearchResponse};
use crate::store::{Store, StoredProvision};
use crate::text::{fts_or_query, snippet};
use crate::vector::{cosine, rrf_fuse, RRF_K};
use std::collections::{HashMap, HashSet};

const ISSUE_VECTOR_TOP: usize = 12;
const PROVISION_VECTOR_TOP: usize = 80;
const FTS_TOP: usize = 80;
/// Optional expansion cap. The default search path leaves this unset.
pub const ISSUE_EXPAND_CAP: usize = 2;

#[derive(Clone, Debug)]
pub struct SearchOptions {
    pub query: String,
    pub as_of: Option<String>,
    pub top_k: usize,
    pub issues_enabled: bool,
    pub fts_enabled: bool,
    pub vector_enabled: bool,
    /// Maximum provisions expanded from one matched issue. `None` means no cap.
    pub issue_expand_cap: Option<usize>,
    /// When set, a child issue is expanded only if its own trigger score meets
    /// this threshold. `None` restores parent-match expansion.
    pub child_own_threshold: Option<f32>,
    /// When set, keep only provisions from these law identifiers.
    pub law_ids: Option<Vec<String>>,
    /// Expand top candidates through the provision reference graph.
    pub graph_enabled: bool,
    /// Number of top fused candidates whose references are expanded.
    pub graph_top_n: usize,
    /// Score multiplier applied to a referenced or referencing provision.
    pub graph_decay: f32,
}

pub fn search(
    store: &Store,
    issues: Option<&IssueCatalog>,
    vectors: Option<&VectorRuntime>,
    options: &SearchOptions,
) -> Result<SearchResponse> {
    let mut corpus = store.load_search_corpus(options.as_of.as_deref())?;
    if let Some(law_ids) = &options.law_ids {
        corpus.retain(|provision| law_ids.iter().any(|law_id| law_id == &provision.law_id));
    }
    let by_id: HashMap<i64, &StoredProvision> = corpus.iter().map(|p| (p.id, p)).collect();
    let by_key: HashMap<(String, String), &StoredProvision> = corpus
        .iter()
        .map(|p| ((p.law_id.clone(), p.path.clone()), p))
        .collect();

    let mut lists: Vec<Vec<(String, String)>> = Vec::new();
    let mut matched_issues: HashMap<(String, String), HashSet<String>> = HashMap::new();

    if options.issues_enabled {
        if let Some(catalog) = issues {
            let mut ranked = Vec::new();
            for m in catalog.match_query_with(&options.query, options.child_own_threshold) {
                expand_issue(
                    catalog,
                    &m.issue_id,
                    m.score,
                    &by_key,
                    options.issue_expand_cap,
                    &mut ranked,
                    &mut matched_issues,
                );
            }
            ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            lists.push(dedup_keys(ranked.into_iter().map(|(k, _)| k).collect()));
        }
    }

    if options.fts_enabled {
        if let Some(match_query) = fts_or_query(&options.query, 48) {
            let mut fts = store.fts_scores(&match_query, options.as_of.as_deref())?;
            fts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            let mut keys = Vec::new();
            for (id, _) in fts.into_iter().take(FTS_TOP) {
                let Some(provision) = by_id.get(&id) else {
                    continue;
                };
                if provision.level == "article" {
                    continue;
                }
                keys.push((provision.law_id.clone(), provision.path.clone()));
            }
            lists.push(keys);
        }
    }

    if options.vector_enabled {
        let runtime = vectors.ok_or_else(|| {
            crate::error::Error::msg("vector search requested but no embedding runtime was loaded")
        })?;
        let query_vec = runtime.embedder.embed_query(&options.query)?;

        if let Some(catalog) = issues {
            let mut issue_scores: Vec<(String, f32)> = runtime
                .issues
                .iter()
                .map(|(id, vector)| (id.clone(), cosine(&query_vec, vector)))
                .collect();
            issue_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            let mut ranked = Vec::new();
            for (issue_id, score) in issue_scores.into_iter().take(ISSUE_VECTOR_TOP) {
                expand_issue(
                    catalog,
                    &issue_id,
                    score,
                    &by_key,
                    options.issue_expand_cap,
                    &mut ranked,
                    &mut matched_issues,
                );
            }
            ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            lists.push(dedup_keys(ranked.into_iter().map(|(k, _)| k).collect()));
        }

        let mut provision_scores: Vec<((String, String), f32)> = Vec::new();
        for (id, vector) in &runtime.provisions {
            let Some(provision) = by_id.get(id) else {
                continue;
            };
            provision_scores.push((
                (provision.law_id.clone(), provision.path.clone()),
                cosine(&query_vec, vector),
            ));
        }
        provision_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        lists.push(
            provision_scores
                .into_iter()
                .take(PROVISION_VECTOR_TOP)
                .map(|(k, _)| k)
                .collect(),
        );
    }

    let mut fused = rrf_fuse(&lists, RRF_K);
    let mut referenced_from: HashMap<(String, String), Vec<crate::model::ReferenceEvidence>> =
        HashMap::new();
    if options.graph_enabled {
        fused = expand_graph(
            store,
            &by_key,
            fused,
            options.graph_top_n,
            options.graph_decay,
            &mut referenced_from,
        )?;
    }
    let mut hits = Vec::new();
    for (idx, (key, score)) in fused.into_iter().take(options.top_k.max(1)).enumerate() {
        let Some(provision) = by_key.get(&key) else {
            continue;
        };
        let mut issue_ids: Vec<String> = matched_issues
            .get(&key)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default();
        issue_ids.sort();
        hits.push(SearchHit {
            rank: idx + 1,
            law_id: provision.law_id.clone(),
            path: provision.path.clone(),
            law_title: provision.law_title.clone(),
            snippet: snippet(&provision.text, 160),
            matched_issue_ids: issue_ids,
            source_url: provision.source_url.clone(),
            law_revision_id: provision.law_revision_id.clone(),
            amendment_enforcement_date: provision.amendment_enforcement_date.clone(),
            source_updated_at: provision.source_updated_at.clone(),
            content_sha256: provision.content_sha256.clone(),
            score,
            referenced_from: referenced_from.remove(&key).unwrap_or_default(),
        });
    }

    Ok(SearchResponse {
        query: options.query.clone(),
        as_of: options.as_of.clone(),
        top_k: options.top_k,
        issues_enabled: options.issues_enabled,
        fts_enabled: options.fts_enabled,
        vector_enabled: options.vector_enabled,
        hits,
    })
}

fn expand_issue(
    catalog: &IssueCatalog,
    issue_id: &str,
    score: f32,
    by_key: &HashMap<(String, String), &StoredProvision>,
    cap: Option<usize>,
    ranked: &mut Vec<((String, String), f32)>,
    matched_issues: &mut HashMap<(String, String), HashSet<String>>,
) {
    let Some(issue) = catalog.get(issue_id) else {
        return;
    };
    let mut provisions: Vec<_> = issue.provisions.iter().collect();
    if cap.is_some() {
        provisions.sort_by(|a, b| {
            role_weight(&b.role)
                .partial_cmp(&role_weight(&a.role))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.path.cmp(&b.path))
        });
    }
    let limit = cap.unwrap_or(usize::MAX);
    for provision in provisions.into_iter().take(limit) {
        let key = (provision.law_id.clone(), provision.path.clone());
        if !by_key.contains_key(&key) {
            continue;
        }
        ranked.push((key.clone(), score * role_weight(&provision.role)));
        matched_issues
            .entry(key)
            .or_default()
            .insert(issue_id.to_string());
    }
}

fn expand_graph(
    store: &Store,
    by_key: &HashMap<(String, String), &StoredProvision>,
    fused: Vec<((String, String), f32)>,
    top_n: usize,
    decay: f32,
    referenced_from: &mut HashMap<(String, String), Vec<crate::model::ReferenceEvidence>>,
) -> Result<Vec<((String, String), f32)>> {
    let mut scores: HashMap<(String, String), f32> = fused.iter().cloned().collect();
    let seeds: Vec<_> = fused.iter().take(top_n.max(1)).cloned().collect();
    let mut edges_by_revision: HashMap<(String, String), Vec<crate::model::ReferenceEdge>> =
        HashMap::new();
    for (key, seed_score) in seeds {
        let Some(provision) = by_key.get(&key) else {
            continue;
        };
        let rev = (provision.law_id.clone(), provision.law_revision_id.clone());
        if !edges_by_revision.contains_key(&rev) {
            edges_by_revision.insert(rev.clone(), store.load_reference_edges(&rev.0, &rev.1)?);
        }
        let Some(edges) = edges_by_revision.get(&rev) else {
            continue;
        };
        for edge in edges {
            let outgoing = path_matches(&edge.from_path, &key.1);
            let incoming = path_matches(&edge.to_path, &key.1);
            if !outgoing && !incoming {
                continue;
            }
            let target_path = if outgoing {
                &edge.to_path
            } else {
                &edge.from_path
            };
            for resolved in resolve_paths(target_path, by_key, &key.0) {
                let target = (key.0.clone(), resolved);
                if target == key {
                    continue;
                }
                let decayed = seed_score * decay;
                scores
                    .entry(target.clone())
                    .and_modify(|score| *score = score.max(decayed))
                    .or_insert(decayed);
                referenced_from
                    .entry(target)
                    .or_default()
                    .push(crate::model::ReferenceEvidence {
                        law_id: key.0.clone(),
                        path: key.1.clone(),
                        kind: edge.kind.clone(),
                        direction: if outgoing {
                            "cites".to_string()
                        } else {
                            "cited_by".to_string()
                        },
                    });
            }
        }
    }
    let mut ranked: Vec<_> = scores.into_iter().collect();
    ranked.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    Ok(ranked)
}

fn path_matches(edge_path: &str, hit_path: &str) -> bool {
    hit_path == edge_path || hit_path.starts_with(&format!("{edge_path}/"))
}

fn resolve_paths(
    path: &str,
    by_key: &HashMap<(String, String), &StoredProvision>,
    law_id: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    if by_key.contains_key(&(law_id.to_string(), path.to_string())) {
        out.push(path.to_string());
    }
    let prefix = format!("{path}/");
    for (key_law, key_path) in by_key.keys() {
        if key_law == law_id
            && key_path.starts_with(&prefix)
            && !key_path[prefix.len()..].contains('/')
        {
            // Prefer paragraph children of an article-only citation.
            if path.matches('/').count() == 0 {
                out.push(key_path.clone());
            }
        }
    }
    if out.is_empty() {
        for (key_law, key_path) in by_key.keys() {
            if key_law == law_id && key_path.starts_with(&prefix) {
                out.push(key_path.clone());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn dedup_keys(keys: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for key in keys {
        if seen.insert(key.clone()) {
            out.push(key);
        }
    }
    out
}
