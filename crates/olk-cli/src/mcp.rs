use olk_core::embed::VectorRuntime;
use olk_core::issues::{load_issues, IssueCatalog};
use olk_core::search::{search, SearchOptions};
use olk_core::store::Store;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{tool, tool_handler, tool_router, ServerHandler, ServiceExt};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const DISCLAIMER: &str =
    "OLK returns cited provisions and issue records as evidence. It does not provide legal advice or determine legality.";

#[derive(Clone)]
pub struct OlkMcp {
    state: Arc<Mutex<ServerState>>,
}

struct ServerState {
    store: Store,
    catalog: IssueCatalog,
    vectors: Option<VectorRuntime>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct SearchParams {
    /// Specification or scenario text to search for.
    query: String,
    /// Maximum number of provision hits. Defaults to 10.
    top_k: Option<usize>,
    /// Optional law identifiers that restrict the search.
    law_ids: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ShowParams {
    /// Law identifier.
    law_id: String,
    /// Optional provision path such as art12_6/para1.
    path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct IssueParams {
    /// Issue identifier from the OLK catalogue.
    id: String,
}

impl OlkMcp {
    pub fn load(db: &Path, issues_dir: &Path, model_cache: &Path) -> anyhow::Result<Self> {
        let store = Store::open(db)?;
        let catalog = load_issues(issues_dir)?;
        let started = Instant::now();
        let vectors = match VectorRuntime::load(&store, model_cache) {
            Ok(runtime) => {
                eprintln!(
                    "loaded embedding runtime in {:.3}s",
                    started.elapsed().as_secs_f64()
                );
                Some(runtime)
            }
            Err(err) => {
                eprintln!("vector search unavailable: {err}");
                None
            }
        };
        Ok(Self {
            state: Arc::new(Mutex::new(ServerState {
                store,
                catalog,
                vectors,
            })),
        })
    }
}

#[tool_router]
impl OlkMcp {
    #[tool(
        description = "Search stored provisions for a specification. Returns cited hits with scores, issue ids, and source links. Not legal advice."
    )]
    fn search(
        &self,
        Parameters(params): Parameters<SearchParams>,
    ) -> Result<CallToolResult, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        let vector_enabled = state.vectors.is_some();
        let response = search(
            &state.store,
            Some(&state.catalog),
            state.vectors.as_ref(),
            &SearchOptions {
                query: params.query,
                as_of: None,
                top_k: params.top_k.unwrap_or(10),
                issues_enabled: true,
                fts_enabled: true,
                vector_enabled,
                issue_expand_cap: None,
                child_own_threshold: None,
                law_ids: params.law_ids,
                graph_enabled: false,
                graph_top_n: 10,
                graph_decay: 0.5,
            },
        )
        .map_err(|e| e.to_string())?;
        let hits: Vec<Value> = response
            .hits
            .iter()
            .map(|hit| {
                json!({
                    "rank": hit.rank,
                    "law_id": hit.law_id,
                    "path": hit.path,
                    "heading": hit.law_title,
                    "score": hit.score,
                    "matched_issue_ids": hit.matched_issue_ids,
                    "source_url": hit.source_url,
                    "egov_url": egov_law_url(&hit.law_id),
                    "law_revision_id": hit.law_revision_id,
                    "content_sha256": hit.content_sha256,
                    "snippet": hit.snippet,
                    "referenced_from": hit.referenced_from,
                })
            })
            .collect();
        json_result(json!({
            "disclaimer": DISCLAIMER,
            "query": response.query,
            "hits": hits,
        }))
    }

    #[tool(
        description = "Show stored provision text for a law and optional path, with source provenance. Not legal advice."
    )]
    fn show(&self, Parameters(params): Parameters<ShowParams>) -> Result<CallToolResult, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        let response = state
            .store
            .show(&params.law_id, params.path.as_deref(), None)
            .map_err(|e| e.to_string())?;
        json_result(json!({
            "disclaimer": DISCLAIMER,
            "law_id": response.law_id,
            "law_title": response.law_title,
            "law_revision_id": response.law_revision_id,
            "source_url": response.source_url,
            "egov_url": egov_law_url(&response.law_id),
            "content_sha256": response.content_sha256,
            "fetched_at": response.fetched_at,
            "provisions": response.provisions,
        }))
    }

    #[tool(
        description = "Return one issue catalogue record, including linked provisions and source citations. Not legal advice."
    )]
    fn get_issue(
        &self,
        Parameters(params): Parameters<IssueParams>,
    ) -> Result<CallToolResult, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        let issue = state
            .catalog
            .get(&params.id)
            .ok_or_else(|| format!("issue {} is not in the catalogue", params.id))?;
        json_result(json!({
            "disclaimer": DISCLAIMER,
            "issue": issue,
        }))
    }
}

#[tool_handler(
    name = "olk",
    version = "0.1.0",
    instructions = "OLK is a local legal-knowledge server. Use search, show, and get_issue to retrieve cited provisions and issue records. Results are evidence candidates with source URLs. OLK does not provide legal advice and does not determine whether conduct is lawful."
)]
impl ServerHandler for OlkMcp {}

pub async fn serve(db: PathBuf, issues_dir: PathBuf, model_cache: PathBuf) -> anyhow::Result<()> {
    let server = OlkMcp::load(&db, &issues_dir, &model_cache)?;
    let service = server.serve(rmcp::transport::stdio()).await?;
    service.waiting().await?;
    Ok(())
}

fn json_result(value: Value) -> Result<CallToolResult, String> {
    let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
}

fn egov_law_url(law_id: &str) -> String {
    format!("https://laws.e-gov.go.jp/law/{law_id}")
}
