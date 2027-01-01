use serde::{Deserialize, Serialize};

pub const PARSER_VERSION: &str = "olk-core/0.1.0";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceDocument {
    pub source_id: String,
    pub request_url: String,
    pub fetched_at: String,
    pub source_updated_at: Option<String>,
    pub content_sha256: String,
    pub media_type: String,
    pub raw_xml: Vec<u8>,
    pub parser_version: String,
    pub jurisdiction: String,
    pub reuse_policy: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LawRevision {
    pub law_id: String,
    pub law_revision_id: String,
    pub law_title: String,
    pub law_num: Option<String>,
    pub promulgation_date: Option<String>,
    pub amendment_enforcement_date: Option<String>,
    pub source_updated_at: Option<String>,
    pub as_of: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProvisionRecord {
    pub law_id: String,
    pub law_revision_id: String,
    pub path: String,
    pub level: String,
    pub caption: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IngestBatch {
    pub source: SourceDocument,
    pub revision: LawRevision,
    pub provisions: Vec<ProvisionRecord>,
    #[serde(default)]
    pub references: Vec<ReferenceEdge>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReferenceEdge {
    pub law_id: String,
    pub law_revision_id: String,
    pub from_path: String,
    pub to_path: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReferenceEvidence {
    pub law_id: String,
    pub path: String,
    pub kind: String,
    pub direction: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchHit {
    pub rank: usize,
    pub law_id: String,
    pub path: String,
    pub law_title: String,
    pub snippet: String,
    pub matched_issue_ids: Vec<String>,
    pub source_url: String,
    pub law_revision_id: String,
    pub amendment_enforcement_date: Option<String>,
    pub source_updated_at: Option<String>,
    pub content_sha256: String,
    pub score: f32,
    #[serde(default)]
    pub referenced_from: Vec<ReferenceEvidence>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub as_of: Option<String>,
    pub top_k: usize,
    pub issues_enabled: bool,
    pub fts_enabled: bool,
    pub vector_enabled: bool,
    pub hits: Vec<SearchHit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShowProvision {
    pub path: String,
    pub level: String,
    pub caption: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShowResponse {
    pub law_id: String,
    pub law_title: String,
    pub law_revision_id: String,
    pub amendment_enforcement_date: Option<String>,
    pub source_url: String,
    pub content_sha256: String,
    pub fetched_at: String,
    pub provisions: Vec<ShowProvision>,
}
