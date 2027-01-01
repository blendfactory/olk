use crate::error::{Error, Result};
use crate::text::{longest_common_substring_len, normalize, trigram_coverage};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const MATCH_THRESHOLD: f32 = 0.36;
/// A child is expanded only when its own trigger score reaches this value.
/// A parent match alone is not enough.
pub const CHILD_OWN_THRESHOLD: f32 = 0.36;

#[derive(Clone, Debug, Deserialize)]
pub struct IssueProvision {
    pub law_id: String,
    pub path: String,
    pub role: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct IssueRecord {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub triggers: Vec<String>,
    #[serde(default)]
    pub provisions: Vec<IssueProvision>,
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
        for issue in &self.issues {
            if issue.parent.is_none() {
                continue;
            }
            let own = *scores.get(&issue.id).unwrap_or(&0.0);
            if own >= CHILD_OWN_THRESHOLD {
                matched_ids.insert(issue.id.clone());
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
    fn parent_match_does_not_expand_unrelated_child() {
        let parent = IssueRecord {
            id: "parent".into(),
            title: "parent".into(),
            summary: String::new(),
            triggers: vec!["自宅を訪問して販売する".into()],
            provisions: vec![],
            parent: None,
        };
        let child = IssueRecord {
            id: "child".into(),
            title: "child".into(),
            summary: String::new(),
            triggers: vec!["抽選で当たる確率を表示する".into()],
            provisions: vec![],
            parent: Some("parent".into()),
        };
        let catalog = IssueCatalog {
            issues: vec![parent, child],
        };
        let matched: Vec<_> = catalog
            .match_query("自宅を訪問して販売する営業をする")
            .into_iter()
            .map(|m| m.issue_id)
            .collect();
        assert!(matched.contains(&"parent".to_string()));
        assert!(!matched.contains(&"child".to_string()));
    }

    #[test]
    fn exact_trigger_containment_scores_one() {
        let issue = IssueRecord {
            id: "demo".into(),
            title: "demo".into(),
            summary: String::new(),
            triggers: vec!["会員登録フォームの近くに使い道を書く".into()],
            provisions: vec![],
            parent: None,
        };
        let score = score_issue("画面に会員登録フォームの近くに使い道を書く欄を置く", &issue);
        assert!((score - 1.0).abs() < f32::EPSILON);
    }
}
