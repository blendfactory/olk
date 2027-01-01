# Open Legal Knowledge

> Open law. Verifiable knowledge.

Open Legal Knowledge (OLK) is open, verifiable, and versioned legal knowledge
infrastructure built in Rust. It is intended to give search systems, analysis
tools, and AI agents access to legal materials that remain traceable to their
original sources.

Legal information is commonly published across incompatible systems, without a
shared representation for provenance, revisions, or the period in which a rule
was effective. OLK provides a jurisdiction-neutral core for representing those
facts while keeping source-specific collection and parsing in adapters.

Japan is the first reference jurisdiction, and the e-Gov Laws API Version 2 is
the first planned source. Neither the model nor the project scope is limited to
Japan.

## Goals

- Preserve source material without silently rewriting it.
- Trace every derived record to its source URL, retrieval time, content hash,
  parser version, jurisdiction, and reuse policy.
- Represent legal-material and provision versions, sourced legal effects, and
  applicability.
- Support reproducible imports and point-in-time queries.
- Separate a jurisdiction-neutral core from jurisdiction and publisher-specific
  adapters.
- Make legal data usable through stable APIs and versioned data or rule packs.

## Non-goals

- Providing legal advice or making final determinations of legality.
- Treating AI output, embeddings, or vector search results as authoritative.
- Scraping or redistributing materials without confirmed permission.
- Modelling every jurisdiction in the first release.
- Building a large web interface as part of the initial MVP.

## Design principles

**Provenance first.** Normalized data must always lead back to the retrieved
bytes and their source. Publication, effective, source-update, retrieval, and
query-as-of dates are distinct concepts.

**Jurisdiction-neutral core.** Courts, citation systems, binding authority,
commencement rules, and languages vary. The core represents these differences
instead of embedding one country's assumptions.

**Adapters at the boundary.** e-Gov, EUR-Lex, legislation.gov.uk, and other
publishers have different protocols and formats. Their transport and parsing
logic belongs outside the core:

```text
jurisdiction-neutral core
            ^
     source adapter API
            ^
 e-Gov / EUR-Lex / other adapters
```

**Cases are not automatically precedents.** A decision and claims about its
precedential status, authority, or citation relationships are separate records.

**Code and data rights are separate.** Each source carries its own license,
reuse, and redistribution metadata. The repository's code license and the
rights attached to imported datasets must not be conflated.

## Proposed architecture

```text
crates/
├── olk-core/         jurisdiction-neutral domain model and adapter contracts
├── olk-source-egov/  e-Gov source adapter
└── olk-cli/          command-line interface
```

This is a candidate rather than a committed workspace layout. Source parsing
changes for reasons unrelated to the core model, and applications should not
depend on an e-Gov-specific schema. Crates will only be introduced after their
responsibilities and boundaries are documented.

Production code will be written in Rust. Python and a Python runtime will not be
required.

## Current status

OLK now includes a minimal local search path: e-Gov ingest, SQLite storage,
provision search, local semantic retrieval, evaluation, and a stdio MCP
server. The broader domain model and public API are not implemented yet. See
[ADR 0008](docs/adr/0008-use-sqlite-for-minimal-provision-search.md),
[ADR 0009](docs/adr/0009-add-local-semantic-retrieval.md), and
[ADR 0010](docs/adr/0010-serve-search-over-stdio-mcp.md).

## Local CI

Run `tools/ci.sh` before pushing to `main`. It checks `cargo fmt --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`, and
`tools/validate.py`, then syncs the reference laws and prints aggregate recall
for the development set, holdout v1, holdout v2, and holdout v3. Holdout v2
and holdout v3 print aggregates only. Evaluation numbers are reported and do not fail the script.
Pass `--skip-eval` to omit the sync and evaluation steps.

## Build, sync, search, and evaluate

```text
cargo build --release
./target/release/olk sync --laws 415AC0000000057,337AC0000000134,351AC0000000057
./target/release/olk search "会員登録画面で氏名と連絡先を入力してもらう" --top-k 10
./target/release/olk show 337AC0000000134 art5/para1/item1
./target/release/olk eval --cases eval/cases --top-k 10
./target/release/olk mcp
```

`olk mcp` serves `search`, `show`, and `get_issue` on stdio. It loads the
embedding model once at startup. See [docs/mcp.md](docs/mcp.md) for a client
registration example. The server returns cited evidence and does not provide
legal advice.

The default database path is `.olk/olk.db`. `olk sync` also downloads the local
embedding model into `.olk/models/` and stores vectors in the same database.
The default model is `cl-nagoya/ruri-v3-310m`.
Search combines FTS, issue triggers, and vectors unless `--no-fts`,
`--no-issues`, or `--no-vector` is set. `olk sync --model` selects the
embedding model; search uses the model recorded in the database.
`--issue-expand-cap` and `--child-own-threshold` are optional ranking
controls and are off by default. `--graph` adds provisions cited by, or
citing, the top hits. Reference-graph expansion is off by default. `--json` prints machine-readable
output. Search results are cited provision candidates, not determinations of
legality.

## Documentation

Project terminology, architecture, decision records, source assessments,
jurisdiction profiles, research, and the roadmap are indexed in
[`docs/README.md`](docs/README.md).

## MVP roadmap

1. Fetch and preserve original source bytes.
2. Record source identity, URLs, timestamps, reuse policy, and content hashes.
3. Normalize source documents into legal-material, provision, and version
   records.
4. Model amendments, provision-level legal effects, partial commencement, and
   applicability.
5. Detect source changes and retrieve the version effective at a given time.
6. Validate the pipeline with deterministic fixtures.
7. Add a stable read API or versioned data-pack interface.

## License

The source code is licensed under the Apache License, Version 2.0. See
[LICENSE](LICENSE) and [NOTICE](NOTICE).

The issue catalogue in [`issues/`](issues/) and the evaluation data in
[`eval/`](eval/) are licensed under Creative Commons Attribution 4.0
International. See [`issues/LICENSE`](issues/LICENSE) and
[`eval/LICENSE`](eval/LICENSE).

Those datasets were created and adapted from published materials of the
Consumer Affairs Agency, the Personal Information Protection Commission, and
other cited sources. Each file's `sources` or `source.url` field identifies the
source. The datasets are not official publications.

This repository does not include e-Gov statute text. Law data is fetched at
sync time and stored locally.

## Open decisions

- A machine-readable vocabulary for dataset licenses and reuse restrictions.
- Long-term original-material storage and persistence. The minimal search path
  uses SQLite; see ADR 0008.
- The common interchange schema and relationship to standards such as
  Akoma Ntoso.

## Disclaimer

OLK is infrastructure for organizing and verifying legal information. It does
not provide legal advice, and its outputs are not a substitute for consulting
official sources or qualified professionals.
