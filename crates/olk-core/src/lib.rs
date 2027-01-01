//! Jurisdiction-neutral storage, search, and evaluation.
//!
//! Source-specific fetching and XML parsing live in adapters. This crate stores
//! derived provision rows with provenance, searches them, and scores evaluation
//! cases. Search hits are evidence candidates, not legal conclusions.

pub mod embed;
pub mod error;
pub mod eval;
pub mod issues;
pub mod metrics;
pub mod model;
pub mod path;
pub mod search;
pub mod store;
pub mod text;
pub mod vector;

pub use embed::{index_embeddings, resolve_model, Embedder, VectorRuntime, DEFAULT_MODEL_NAME};
pub use error::{Error, Result};
pub use eval::{run_eval, EvalOptions, EvalReport};
pub use issues::{load_issues, IssueCatalog};
pub use metrics::{case_recall, RecallCounts};
pub use model::*;
pub use path::ProvisionPath;
pub use search::{search, SearchOptions};
pub use store::Store;
pub use vector::{cosine, rrf_fuse};
