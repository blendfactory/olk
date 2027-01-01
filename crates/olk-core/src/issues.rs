use crate::error::{Error, Result};
use crate::text::{longest_common_substring_len, normalize, trigram_coverage};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const MATCH_THRESHOLD: f32 = 0.36;
const PARENT_CHILD_FACTOR: f32 = 0.85;
/// Default child-own threshold used when parent inheritance is disabled.
pub const CHILD_OWN_THRESHOLD: f32 = 0.36;

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct IssueProvision {
    pub law_id: String,
    pub path: String,
    pub role: String,
}

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct IssueSource {
    pub kind: String,
    pub title: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<serde_yaml::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
}

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct IssueRecord {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub triggers: Vec<String>,
    #[serde(default)]
    pub provisions: Vec<IssueProvision>,
    #[serde(default)]
    pub sources: Vec<IssueSource>,
    pub parent: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct IssueCatalog {
    pub issues: Vec<IssueRecord>,
}

#[derive(Clone, Debug)]
pub struct IssueMatch {
    pub issue_id: String,
    pub score: f32,
}

impl IssueCatalog {
    pub fn match_query(&self, query: &str) -> Vec<IssueMatch> {
        self.match_query_with(query, None)
    }

    /// Match issues for a query.
    ///
    /// `child_own_threshold`:
    /// - `None` (default): a parent match also expands its children, scored as
    ///   the greater of the child's own score and `0.85` times the parent score.
    /// - `Some(threshold)`: a child is matched only when its own trigger score
    ///   reaches `threshold`. A parent match alone is not enough.
    pub fn match_query_with(
        &self,
        query: &str,
        child_own_threshold: Option<f32>,
    ) -> Vec<IssueMatch> {
        let mut scores: HashMap<String, f32> = HashMap::new();
        for issue in &self.issues {
            scores.insert(issue.id.clone(), score_issue(query, issue));
        }
        let mut matched_ids = std::collections::HashSet::new();
        for issue in &self.issues {
            if *scores.get(&issue.id).unwrap_or(&0.0) >= MATCH_THRESHOLD {
                matched_ids.insert(issue.id.clone());
            }
        }
        match child_own_threshold {
            None => {
                for issue in &self.issues {
                    if let Some(parent) = &issue.parent {
                        let parent_score = *scores.get(parent).unwrap_or(&0.0);
                        if parent_score >= MATCH_THRESHOLD {
                            let boosted = (parent_score * PARENT_CHILD_FACTOR)
                                .max(*scores.get(&issue.id).unwrap_or(&0.0));
                            scores.insert(issue.id.clone(), boosted);
                            matched_ids.insert(issue.id.clone());
                        }
                    }
                }
            }
            Some(threshold) => {
                for issue in &self.issues {
                    if issue.parent.is_none() {
                        continue;
                    }
                    let own = *scores.get(&issue.id).unwrap_or(&0.0);
                    if own >= threshold {
                        matched_ids.insert(issue.id.clone());
                    }
                }
            }
        }
        let mut matches: Vec<IssueMatch> = matched_ids
            .into_iter()
            .map(|issue_id| IssueMatch {
                score: *scores.get(&issue_id).unwrap_or(&0.0),
                issue_id,
            })
            .collect();
        matches.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.issue_id.cmp(&b.issue_id))
        });
        matches
    }

    pub fn get(&self, id: &str) -> Option<&IssueRecord> {
        self.issues.iter().find(|issue| issue.id == id)
    }
}

pub fn load_issues(dir: impl AsRef<Path>) -> Result<IssueCatalog> {
    let dir = dir.as_ref();
    if !dir.is_dir() {
        return Err(Error::msg(format!(
            "issues directory not found: {}",
            dir.display()
        )));
    }
    let mut issues = Vec::new();
    load_issues_recursive(dir, &mut issues)?;
    issues.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(IssueCatalog { issues })
}

fn load_issues_recursive(dir: &Path, out: &mut Vec<IssueRecord>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            load_issues_recursive(&path, out)?;
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("yaml") {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        let issue: IssueRecord = serde_yaml::from_str(&text)?;
        out.push(issue);
    }
    Ok(())
}

pub fn score_issue(query: &str, issue: &IssueRecord) -> f32 {
    let mut best = 0.0f32;
    let normalized_query = normalize(query);
    for trigger in &issue.triggers {
        best = best.max(score_trigger(&normalized_query, trigger));
    }
    best
}

fn score_trigger(normalized_query: &str, trigger: &str) -> f32 {
    let normalized_trigger = normalize(trigger);
    if normalized_trigger.is_empty() {
        return 0.0;
    }
    if normalized_query.contains(&normalized_trigger) {
        return 1.0;
    }
    let coverage = trigram_coverage(trigger, normalized_query);
    let lcs = longest_common_substring_len(trigger, normalized_query) as f32;
    let lcs_score = (lcs / 8.0).min(1.0);
    0.55 * coverage + 0.45 * lcs_score
}

pub fn role_weight(role: &str) -> f32 {
    match role {
        "primary" => 1.0,
        "related" => 0.75,
        "exception" => 0.55,
        _ => 0.6,
    }
}

#[cfg(test)]
mod tests {
    use super::{score_issue, IssueCatalog, IssueRecord};

    #[test]
    fn parent_match_expands_child_by_default() {
        let catalog = parent_child_catalog();
        let matched: Vec<_> = catalog
            .match_query("自宅を訪問して販売する営業をする")
            .into_iter()
            .map(|m| m.issue_id)
            .collect();
        assert!(matched.contains(&"parent".to_string()));
        assert!(matched.contains(&"child".to_string()));
    }

    #[test]
    fn child_own_threshold_blocks_parent_only_expansion() {
        let catalog = parent_child_catalog();
        let matched: Vec<_> = catalog
            .match_query_with(
                "自宅を訪問して販売する営業をする",
                Some(super::CHILD_OWN_THRESHOLD),
            )
            .into_iter()
            .map(|m| m.issue_id)
            .collect();
        assert!(matched.contains(&"parent".to_string()));
        assert!(!matched.contains(&"child".to_string()));
    }

    fn parent_child_catalog() -> IssueCatalog {
        let parent = IssueRecord {
            id: "parent".into(),
            title: "parent".into(),
            summary: String::new(),
            triggers: vec!["自宅を訪問して販売する".into()],
            provisions: vec![],
            sources: vec![],
            parent: None,
        };
        let child = IssueRecord {
            id: "child".into(),
            title: "child".into(),
            summary: String::new(),
            triggers: vec!["抽選で当たる確率を表示する".into()],
            provisions: vec![],
            sources: vec![],
            parent: Some("parent".into()),
        };
        IssueCatalog {
            issues: vec![parent, child],
        }
    }

    #[test]
    fn exact_trigger_containment_scores_one() {
        let issue = IssueRecord {
            id: "demo".into(),
            title: "demo".into(),
            summary: String::new(),
            triggers: vec!["会員登録フォームの近くに使い道を書く".into()],
            provisions: vec![],
            sources: vec![],
            parent: None,
        };
        let score = score_issue("画面に会員登録フォームの近くに使い道を書く欄を置く", &issue);
        assert!((score - 1.0).abs() < f32::EPSILON);
    }
}
