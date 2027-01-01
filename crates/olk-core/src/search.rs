use crate::error::Result;
use crate::issues::{role_weight, IssueCatalog};
use crate::model::{SearchHit, SearchResponse};
use crate::store::{Store, StoredProvision};
use crate::text::{fts_or_query, snippet};
use std::collections::{HashMap, HashSet};

const ISSUE_WEIGHT: f32 = 0.72;
const FTS_WEIGHT: f32 = 0.28;

#[derive(Clone, Debug)]
pub struct SearchOptions {
    pub query: String,
    pub as_of: Option<String>,
    pub top_k: usize,
    pub issues_enabled: bool,
}

pub fn search(
    store: &Store,
    issues: Option<&IssueCatalog>,
    options: &SearchOptions,
) -> Result<SearchResponse> {
    let corpus = store.load_search_corpus(options.as_of.as_deref())?;
    let by_id: HashMap<i64, &StoredProvision> = corpus.iter().map(|p| (p.id, p)).collect();
    let by_key: HashMap<(String, String), &StoredProvision> = corpus
        .iter()
        .map(|p| ((p.law_id.clone(), p.path.clone()), p))
        .collect();

    let mut scores: HashMap<(String, String), f32> = HashMap::new();
    let mut matched_issues: HashMap<(String, String), HashSet<String>> = HashMap::new();

    if options.issues_enabled {
        if let Some(catalog) = issues {
            for m in catalog.match_query(&options.query) {
                let Some(issue) = catalog.get(&m.issue_id) else {
                    continue;
                };
                for provision in &issue.provisions {
                    let key = (provision.law_id.clone(), provision.path.clone());
                    if !by_key.contains_key(&key) {
                        continue;
                    }
                    let add = m.score * role_weight(&provision.role);
                    let entry = scores.entry(key.clone()).or_insert(0.0);
                    *entry = (*entry).max(ISSUE_WEIGHT * add);
                    matched_issues
                        .entry(key)
                        .or_default()
                        .insert(m.issue_id.clone());
                }
            }
        }
    }

    if let Some(match_query) = fts_or_query(&options.query, 48) {
        let fts = store.fts_scores(&match_query, options.as_of.as_deref())?;
        let max = fts
            .iter()
            .map(|(_, score)| *score)
            .fold(0.0f32, f32::max)
            .max(1e-6);
        for (id, raw) in fts {
            let Some(provision) = by_id.get(&id) else {
                continue;
            };
            if provision.level == "article" {
                continue;
            }
            let key = (provision.law_id.clone(), provision.path.clone());
            let entry = scores.entry(key).or_insert(0.0);
            *entry += FTS_WEIGHT * (raw / max);
        }
    }

    let mut ranked: Vec<((String, String), f32)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0 .0.cmp(&b.0 .0))
            .then_with(|| a.0 .1.cmp(&b.0 .1))
    });
    ranked.truncate(options.top_k.max(1));

    let mut hits = Vec::new();
    for (idx, (key, score)) in ranked.into_iter().enumerate() {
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
        });
    }

    Ok(SearchResponse {
        query: options.query.clone(),
        as_of: options.as_of.clone(),
        top_k: options.top_k,
        issues_enabled: options.issues_enabled,
        hits,
    })
}
