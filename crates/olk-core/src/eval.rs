use crate::embed::VectorRuntime;
use crate::error::{Error, Result};
use crate::issues::IssueCatalog;
use crate::metrics::{case_recall, RecallCounts};
use crate::search::{search, SearchOptions};
use crate::store::Store;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
struct EvalCaseFile {
    id: String,
    scenario: String,
    as_of: Option<String>,
    expected: Expected,
    /// Optional split label such as `holdout`. Ignored by scoring.
    #[serde(default)]
    #[allow(dead_code)]
    split: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Expected {
    #[serde(default)]
    provisions: Vec<ExpectedProvision>,
    /// Catalogue links are optional. Holdout cases may leave this empty.
    #[serde(default)]
    #[allow(dead_code)]
    issues: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct ExpectedProvision {
    law_id: String,
    path: String,
    level: String,
}

#[derive(Clone, Debug)]
pub struct EvalOptions {
    pub cases_dir: String,
    pub top_k: usize,
    pub issues_enabled: bool,
    pub fts_enabled: bool,
    pub vector_enabled: bool,
    pub issue_expand_cap: Option<usize>,
    pub child_own_threshold: Option<f32>,
    pub graph_enabled: bool,
    pub graph_top_n: usize,
    pub graph_decay: f32,
}

#[derive(Clone, Debug, Serialize)]
pub struct EvalCaseResult {
    pub id: String,
    pub as_of: Option<String>,
    pub must_found: usize,
    pub must_total: usize,
    pub should_found: usize,
    pub should_total: usize,
    pub must_recall: Option<f32>,
    pub should_recall: Option<f32>,
    pub missed_must: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct EvalReport {
    pub top_k: usize,
    pub issues_enabled: bool,
    pub fts_enabled: bool,
    pub vector_enabled: bool,
    pub cases: Vec<EvalCaseResult>,
    pub overall: RecallCounts,
    pub overall_must_recall: Option<f32>,
    pub overall_should_recall: Option<f32>,
}

pub fn run_eval(
    store: &Store,
    issues: Option<&IssueCatalog>,
    vectors: Option<&VectorRuntime>,
    options: &EvalOptions,
) -> Result<EvalReport> {
    let cases = load_cases(Path::new(&options.cases_dir))?;
    let mut results = Vec::new();
    let mut overall = RecallCounts::default();

    for case in cases {
        let response = search(
            store,
            issues,
            vectors,
            &SearchOptions {
                query: case.scenario.clone(),
                as_of: case.as_of.clone(),
                top_k: options.top_k,
                issues_enabled: options.issues_enabled,
                fts_enabled: options.fts_enabled,
                vector_enabled: options.vector_enabled,
                issue_expand_cap: options.issue_expand_cap,
                child_own_threshold: options.child_own_threshold,
                law_ids: None,
                graph_enabled: options.graph_enabled,
                graph_top_n: options.graph_top_n,
                graph_decay: options.graph_decay,
            },
        )?;
        let retrieved: Vec<(String, String)> = response
            .hits
            .iter()
            .map(|hit| (hit.law_id.clone(), hit.path.clone()))
            .collect();
        let gold: Vec<(String, String, String)> = case
            .expected
            .provisions
            .iter()
            .map(|p| (p.law_id.clone(), p.path.clone(), p.level.clone()))
            .collect();
        let counts = case_recall(&gold, &retrieved);
        let retrieved_set: std::collections::HashSet<(String, String)> =
            retrieved.into_iter().collect();
        let missed_must = case
            .expected
            .provisions
            .iter()
            .filter(|p| p.level == "must")
            .filter(|p| !retrieved_set.contains(&(p.law_id.clone(), p.path.clone())))
            .map(|p| format!("{} {}", p.law_id, p.path))
            .collect();
        overall.add(&counts);
        results.push(EvalCaseResult {
            id: case.id,
            as_of: case.as_of,
            must_found: counts.must_found,
            must_total: counts.must_total,
            should_found: counts.should_found,
            should_total: counts.should_total,
            must_recall: counts.must_recall(),
            should_recall: counts.should_recall(),
            missed_must,
        });
    }

    Ok(EvalReport {
        top_k: options.top_k,
        issues_enabled: options.issues_enabled,
        fts_enabled: options.fts_enabled,
        vector_enabled: options.vector_enabled,
        overall_must_recall: overall.must_recall(),
        overall_should_recall: overall.should_recall(),
        overall,
        cases: results,
    })
}

fn load_cases(dir: &Path) -> Result<Vec<EvalCaseFile>> {
    if !dir.is_dir() {
        return Err(Error::msg(format!(
            "eval cases directory not found: {}",
            dir.display()
        )));
    }
    let mut files: Vec<_> = fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("yaml"))
        .collect();
    files.sort();
    let mut cases = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path)?;
        let case: EvalCaseFile = serde_yaml::from_str(&text)?;
        cases.push(case);
    }
    Ok(cases)
}

#[cfg(test)]
mod tests {
    use super::EvalCaseFile;

    #[test]
    fn holdout_yaml_accepts_split_and_empty_issues() {
        let yaml = r#"
id: ho-0001
split: holdout
scenario: demo
as_of: 2024-01-01
expected:
  provisions:
    - law_id: 337AC0000000134
      path: art5/para1/item1
      level: must
  issues: []
"#;
        let case: EvalCaseFile = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(case.id, "ho-0001");
        assert_eq!(case.split.as_deref(), Some("holdout"));
        assert!(case.expected.issues.is_empty());
    }
}
