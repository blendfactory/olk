//! e-Gov Laws API Version 2 adapter.
//!
//! This crate owns e-Gov URLs, XML structure, and source identifiers. It emits
//! jurisdiction-neutral ingest batches for `olk-core`.

pub mod fetch;
pub mod parse;
pub mod refs;

pub use fetch::{fetch_law, FetchOptions, FetchedLaw, SOURCE_ID};
pub use parse::{parse_law_xml, PARSER_VERSION};

use olk_core::error::Result;
use olk_core::model::IngestBatch;

pub fn ingest_law(law_id: &str, as_of: Option<&str>) -> Result<IngestBatch> {
    let fetched = fetch_law(
        law_id,
        &FetchOptions {
            as_of: as_of.map(str::to_string),
        },
    )?;
    parse_law_xml(&fetched)
}
