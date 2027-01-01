mod mcp;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use olk_core::embed::{index_embeddings, VectorRuntime};
use olk_core::eval::{run_eval, EvalOptions};
use olk_core::issues::load_issues;
use olk_core::search::{search, SearchOptions};
use olk_core::store::Store;
use olk_source_egov::ingest_law;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "olk", about = "Open Legal Knowledge command-line interface")]
struct Cli {
    /// SQLite database path.
    #[arg(long, global = true, default_value = ".olk/olk.db")]
    db: PathBuf,
    /// Issue catalogue directory.
    #[arg(long, global = true, default_value = "issues")]
    issues: PathBuf,
    /// Embedding model cache directory. Defaults to `<db parent>/models`.
    #[arg(long, global = true)]
    model_cache: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Fetch laws from e-Gov API v2, store provisions, and build embeddings.
    Sync {
        /// Comma-separated e-Gov law identifiers.
        #[arg(long)]
        laws: String,
        /// Optional source as-of date (YYYY-MM-DD). Defaults to the current revision.
        #[arg(long)]
        as_of: Option<String>,
        /// Embedding model name. Search uses the model recorded in the database.
        #[arg(long, default_value = "cl-nagoya/ruri-v3-310m")]
        model: String,
    },
    /// Search stored provisions.
    Search {
        query: String,
        #[arg(long)]
        as_of: Option<String>,
        #[arg(long, default_value_t = 10)]
        top_k: usize,
        #[arg(long)]
        json: bool,
        /// Disable issue-trigger matching.
        #[arg(long)]
        no_issues: bool,
        /// Disable FTS5 full-text matching.
        #[arg(long)]
        no_fts: bool,
        /// Disable issue-vector and provision-vector matching.
        #[arg(long)]
        no_vector: bool,
        /// Cap provisions expanded from one matched issue. Unset means no cap.
        #[arg(long)]
        issue_expand_cap: Option<usize>,
        /// Require a child issue's own trigger score. Unset keeps parent expansion.
        #[arg(long)]
        child_own_threshold: Option<f32>,
        /// Expand top hits through the provision reference graph.
        #[arg(long)]
        graph: bool,
        /// Disable reference-graph expansion.
        #[arg(long)]
        no_graph: bool,
        /// Number of top hits whose references are expanded.
        #[arg(long, default_value_t = 10)]
        graph_top_n: usize,
        /// Score multiplier for a referenced or referencing provision.
        #[arg(long, default_value_t = 0.5)]
        graph_decay: f32,
    },
    /// Show a stored law or one provision path.
    Show {
        law_id: String,
        path: Option<String>,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        as_of: Option<String>,
    },
    /// Run evaluation cases and report must/should recall.
    Eval {
        #[arg(long, default_value = "eval/cases")]
        cases: PathBuf,
        #[arg(long, default_value_t = 10)]
        top_k: usize,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        no_issues: bool,
        #[arg(long)]
        no_fts: bool,
        #[arg(long)]
        no_vector: bool,
        /// Cap provisions expanded from one matched issue. Unset means no cap.
        #[arg(long)]
        issue_expand_cap: Option<usize>,
        /// Require a child issue's own trigger score. Unset keeps parent expansion.
        #[arg(long)]
        child_own_threshold: Option<f32>,
        /// Expand top hits through the provision reference graph.
        #[arg(long)]
        graph: bool,
        /// Disable reference-graph expansion.
        #[arg(long)]
        no_graph: bool,
        /// Number of top hits whose references are expanded.
        #[arg(long, default_value_t = 10)]
        graph_top_n: usize,
        /// Score multiplier for a referenced or referencing provision.
        #[arg(long, default_value_t = 0.5)]
        graph_decay: f32,
    },
    /// Serve search, show, and get_issue over MCP on stdio.
    Mcp,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Sync {
            ref laws,
            ref as_of,
            ref model,
        } => sync(&cli, laws, as_of.as_deref(), model),
        Command::Search {
            ref query,
            ref as_of,
            top_k,
            json,
            no_issues,
            no_fts,
            no_vector,
            issue_expand_cap,
            child_own_threshold,
            graph,
            no_graph,
            graph_top_n,
            graph_decay,
        } => search_cmd(
            &cli,
            query,
            as_of.clone(),
            top_k,
            json,
            SignalFlags {
                issues: !no_issues,
                fts: !no_fts,
                vector: !no_vector,
            },
            RankingFlags {
                issue_expand_cap,
                child_own_threshold,
            },
            GraphFlags {
                enabled: graph && !no_graph,
                top_n: graph_top_n,
                decay: graph_decay,
            },
        ),
        Command::Show {
            ref law_id,
            ref path,
            json,
            ref as_of,
        } => show_cmd(&cli.db, law_id, path.as_deref(), as_of.as_deref(), json),
        Command::Eval {
            ref cases,
            top_k,
            json,
            no_issues,
            no_fts,
            no_vector,
            issue_expand_cap,
            child_own_threshold,
            graph,
            no_graph,
            graph_top_n,
            graph_decay,
        } => eval_cmd(
            &cli,
            cases,
            top_k,
            json,
            SignalFlags {
                issues: !no_issues,
                fts: !no_fts,
                vector: !no_vector,
            },
            RankingFlags {
                issue_expand_cap,
                child_own_threshold,
            },
            GraphFlags {
                enabled: graph && !no_graph,
                top_n: graph_top_n,
                decay: graph_decay,
            },
        ),
        Command::Mcp => {
            let runtime = tokio::runtime::Runtime::new()?;
            runtime.block_on(mcp::serve(
                cli.db.clone(),
                resolve_dir(&cli.issues),
                model_cache_dir(&cli),
            ))
        }
    }
}

#[derive(Clone, Copy)]
struct SignalFlags {
    issues: bool,
    fts: bool,
    vector: bool,
}

#[derive(Clone, Copy)]
struct RankingFlags {
    issue_expand_cap: Option<usize>,
    child_own_threshold: Option<f32>,
}

#[derive(Clone, Copy)]
struct GraphFlags {
    enabled: bool,
    top_n: usize,
    decay: f32,
}

fn model_cache_dir(cli: &Cli) -> PathBuf {
    cli.model_cache.clone().unwrap_or_else(|| {
        cli.db
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("models")
    })
}

fn sync(cli: &Cli, laws: &str, as_of: Option<&str>, model: &str) -> Result<()> {
    olk_core::resolve_model(model)?;
    let mut store = Store::open(&cli.db)?;
    let ids: Vec<&str> = laws
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if ids.is_empty() {
        anyhow::bail!("--laws must contain at least one law identifier");
    }
    for (idx, law_id) in ids.iter().enumerate() {
        if idx > 0 {
            thread::sleep(Duration::from_millis(350));
        }
        let batch = ingest_law(law_id, as_of).with_context(|| format!("sync {law_id}"))?;
        let count = batch.provisions.len();
        let revision = batch.revision.law_revision_id.clone();
        store.ingest(&batch)?;
        println!(
            "synced {law_id} revision {revision} provisions {count} sha256 {}",
            batch.source.content_sha256
        );
    }
    let issues_dir = resolve_dir(&cli.issues);
    let catalog = if issues_dir.is_dir() {
        Some(load_issues(&issues_dir)?)
    } else {
        None
    };
    index_embeddings(&mut store, catalog.as_ref(), model_cache_dir(cli), model)?;
    println!("embedded provisions and issues with {model}");
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn search_cmd(
    cli: &Cli,
    query: &str,
    as_of: Option<String>,
    top_k: usize,
    json: bool,
    flags: SignalFlags,
    ranking: RankingFlags,
    graph: GraphFlags,
) -> Result<()> {
    let store = Store::open(&cli.db)?;
    let catalog = load_catalog_if_needed(cli, flags)?;
    let vectors = load_vectors_if_needed(&store, cli, flags)?;
    let response = search(
        &store,
        catalog.as_ref(),
        vectors.as_ref(),
        &SearchOptions {
            query: query.to_string(),
            as_of,
            top_k,
            issues_enabled: flags.issues,
            fts_enabled: flags.fts,
            vector_enabled: flags.vector,
            issue_expand_cap: ranking.issue_expand_cap,
            child_own_threshold: ranking.child_own_threshold,
            law_ids: None,
            graph_enabled: graph.enabled,
            graph_top_n: graph.top_n,
            graph_decay: graph.decay,
        },
    )?;
    if json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }
    if response.hits.is_empty() {
        println!("no hits");
        return Ok(());
    }
    for hit in response.hits {
        println!(
            "{:>2}. {} {}  {}",
            hit.rank, hit.law_id, hit.path, hit.law_title
        );
        println!("    {}", hit.snippet);
        if !hit.matched_issue_ids.is_empty() {
            println!("    issues: {}", hit.matched_issue_ids.join(", "));
        }
        if !hit.referenced_from.is_empty() {
            let refs: Vec<String> = hit
                .referenced_from
                .iter()
                .map(|edge| format!("{} {} ({})", edge.direction, edge.path, edge.kind))
                .collect();
            println!("    references: {}", refs.join(", "));
        }
        println!(
            "    source: {}  revision: {}",
            hit.source_url, hit.law_revision_id
        );
    }
    Ok(())
}

fn show_cmd(
    db: &Path,
    law_id: &str,
    path: Option<&str>,
    as_of: Option<&str>,
    json: bool,
) -> Result<()> {
    let store = Store::open(db)?;
    let response = store.show(law_id, path, as_of)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }
    println!("{} {}", response.law_id, response.law_title);
    println!("revision: {}", response.law_revision_id);
    println!("source: {}", response.source_url);
    println!("sha256: {}", response.content_sha256);
    for provision in response.provisions {
        println!("\n{}", provision.path);
        if let Some(caption) = provision.caption {
            println!("{caption}");
        }
        println!("{}", provision.text);
    }
    Ok(())
}

fn eval_cmd(
    cli: &Cli,
    cases: &Path,
    top_k: usize,
    json: bool,
    flags: SignalFlags,
    ranking: RankingFlags,
    graph: GraphFlags,
) -> Result<()> {
    let store = Store::open(&cli.db)?;
    let catalog = load_catalog_if_needed(cli, flags)?;
    let vectors = load_vectors_if_needed(&store, cli, flags)?;
    let report = run_eval(
        &store,
        catalog.as_ref(),
        vectors.as_ref(),
        &EvalOptions {
            cases_dir: resolve_dir(cases).to_string_lossy().to_string(),
            top_k,
            issues_enabled: flags.issues,
            fts_enabled: flags.fts,
            vector_enabled: flags.vector,
            issue_expand_cap: ranking.issue_expand_cap,
            child_own_threshold: ranking.child_own_threshold,
            graph_enabled: graph.enabled,
            graph_top_n: graph.top_n,
            graph_decay: graph.decay,
        },
    )?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }
    println!(
        "eval top-k={} issues={} fts={} vector={}",
        report.top_k,
        on_off(report.issues_enabled),
        on_off(report.fts_enabled),
        on_off(report.vector_enabled)
    );
    println!(
        "{:<12} {:>10} {:>10}  missed must",
        "case", "must", "should"
    );
    for case in &report.cases {
        println!(
            "{:<12} {:>10} {:>10}  {}",
            case.id,
            format_recall(case.must_found, case.must_total),
            format_recall(case.should_found, case.should_total),
            if case.missed_must.is_empty() {
                "-".to_string()
            } else {
                case.missed_must.join("; ")
            }
        );
    }
    println!(
        "overall must recall: {} ({}/{})",
        format_opt(report.overall_must_recall),
        report.overall.must_found,
        report.overall.must_total
    );
    println!(
        "overall should recall: {} ({}/{})",
        format_opt(report.overall_should_recall),
        report.overall.should_found,
        report.overall.should_total
    );
    Ok(())
}

fn load_catalog_if_needed(cli: &Cli, flags: SignalFlags) -> Result<Option<olk_core::IssueCatalog>> {
    if flags.issues || flags.vector {
        Ok(Some(load_issues(resolve_dir(&cli.issues))?))
    } else {
        Ok(None)
    }
}

fn load_vectors_if_needed(
    store: &Store,
    cli: &Cli,
    flags: SignalFlags,
) -> Result<Option<VectorRuntime>> {
    if flags.vector {
        Ok(Some(VectorRuntime::load(store, model_cache_dir(cli))?))
    } else {
        Ok(None)
    }
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}

fn format_recall(found: usize, total: usize) -> String {
    if total == 0 {
        "-".to_string()
    } else {
        format!("{found}/{total}")
    }
}

fn format_opt(value: Option<f32>) -> String {
    match value {
        Some(v) => format!("{:.3}", v),
        None => "-".to_string(),
    }
}

fn resolve_dir(path: &Path) -> PathBuf {
    if path.exists() {
        return path.to_path_buf();
    }
    let mut dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    loop {
        let candidate = dir.join(path);
        if candidate.exists() {
            return candidate;
        }
        if !dir.pop() {
            break;
        }
    }
    path.to_path_buf()
}
