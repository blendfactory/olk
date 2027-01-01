---
status: accepted
date: 2027-01-01
last-reviewed: 2027-01-01
---

# ADR 0008: Use SQLite for Minimal Provision Search

## Status

Accepted for the minimal search implementation. The maintainer selected SQLite
for this step and asked that the choice, alternatives, and consequences be
recorded here.

## Date

2027-01-01.

## Context

OLK needs a first searchable store so that cited, versioned provisions can be
retrieved as evidence and so that evaluation can measure missed `must`
provisions. The long-term persistence decision was previously open
([README](../../README.md), [architecture overview](../architecture/overview.md)).

This decision covers only the minimal search path:

- Ingest selected e-Gov Laws API Version 2 laws.
- Store provision-level rows with provenance.
- Search by Japanese full text and by issue triggers.
- Run the evaluation cases in `eval/cases/`.

It does not select the production multi-source store, the public API, or a
vector index. Those remain later decisions.

The first source adapter is documented in
[the e-Gov assessment](../sources/egov-laws-api-v2.md). Source documents remain
separate from legal materials, as required by
[ADR 0001](0001-separate-legal-materials-from-source-documents.md). e-Gov
revision identifiers remain source-native and are not treated as OLK
`LegalMaterialVersion` identities, as required by
[ADR 0002](0002-define-legal-material-version-semantics.md).

## Decision

### Storage

The minimal implementation stores one SQLite database file, defaulting to
`.olk/olk.db`, with raw source XML written beside it under `.olk/raw/`. Both
paths are local working data and are not committed.

SQLite is chosen for this step because:

- The first corpus is a handful of laws and a few thousand provision rows.
- A single file is easy to rebuild, copy, and inspect.
- FTS5 is available in the bundled SQLite used by the Rust `rusqlite` crate.
- The CLI can run without a separate database server.

Each ingested snapshot records at least:

- source identity and canonical request URL
- `law_id` and `law_revision_id` in the e-Gov source namespace
- retrieval time (`fetched_at`)
- source `updated` time when the API supplies it
- SHA-256 of the raw XML response bytes
- parser and adapter version
- jurisdiction profile reference `JP`
- reuse policy identifier for Public Data License 1.0

Provision rows are keyed by source `law_id`, OLK path, and source revision.
The query `as_of` date is stored separately from retrieval time, source update
time, promulgation, and amendment enforcement dates.

Raw XML is preserved without rewriting. Normalized provision text is a derived
representation and is not treated as authoritative legal text.

### Provision paths

Paths follow the evaluation convention:

- `artN/paraN/itemN`
- branch numbers as `artN_M`
- articles without a numbered paragraph still use `para1`

Only `MainProvision` articles are indexed. Supplementary provisions reuse
article numbers and would collide with that path grammar. Item numbers are
taken from the source `Num` attribute, including range values such as `1:2`.

Search indexes paragraph rows and item rows. Paragraph text includes the
paragraph sentences and descendant item text so that a paragraph-level gold
path can still be retrieved.

### Japanese full-text search

Full-text search uses SQLite FTS5 with the `trigram` tokenizer.

Japanese statute and specification text is not whitespace-delimited. The
default `unicode61` tokenizer therefore produces poor tokens. Trigram indexing
supports substring match without a morphological analyzer and without adding a
Japan-specific tokenizer to the core. The tokenizer is a search implementation
detail; the stored provision text remains the source-derived Japanese string.

A query is normalized, split into overlapping character trigrams, and executed
as an OR match. Ranking uses FTS5 `bm25`. Very short queries fall back to a
substring scan.

### Issue-trigger matching

Issue YAML under `issues/` is loaded at search time. It is not treated as
authoritative law.

For each issue, every trigger is scored against the query after NFKC
normalization and whitespace removal:

- `1.0` if the normalized trigger is a substring of the query
- otherwise a combination of trigger trigram coverage and longest common
  substring length

An issue matches when its best trigger score is at least `0.36`. If a parent
issue matches, its children are also candidates, scored as the greater of the
child's own score and `0.85` times the parent score. Parent records often have
empty `provisions`, so this expansion is required to reach child provisions.
Matching issues contribute their listed provisions. Role weights prefer
`primary` over `related` and `exception`.

Full-text hits and issue-derived provisions are merged by `(law_id, path)`.
The combined score is a weighted sum of the issue score and the normalized
full-text score. `--no-issues` disables the issue layer so evaluation can
measure its effect.

Search returns candidate evidence: law identifier, path, title, snippet,
matched issue identifiers, source URL, and revision fields. It does not judge
legality.

### Evaluation

`olk eval` runs `search` once per case, using the case `scenario` as the query
and the case `as_of` as the query date. A gold provision is retrieved when the
same `law_id` and `path` appear in the top-k hits.

Metrics:

- **must recall** for a case: retrieved `must` provisions divided by gold
  `must` provisions
- **should recall** for a case: retrieved `should` provisions divided by gold
  `should` provisions, or omitted when the case has none
- **overall must recall**: micro-average over all gold `must` provisions
- **overall should recall**: micro-average over all gold `should` provisions
- **top-k**: the cut-off applied to the ranked search list

The primary metric is overall must recall, equivalently the must miss rate
`1 - recall`.

The minimal `sync` command stores the current e-Gov revision unless `--as-of`
is given. Evaluation cases with historical `as_of` dates therefore currently
search the stored current text. That limitation is reported with the baseline
results.

### CLI surface

The first binary is `olk`:

- `olk sync --laws ID[,ID...]`
- `olk search <query> [--as-of DATE] [--top-k N] [--json] [--no-issues]`
- `olk show <law_id> [<path>] [--json]`
- `olk eval [--cases DIR] [--top-k N] [--json] [--no-issues]`

The same core operations are intended to be reusable later from `olk mcp`.
That server is out of scope for this decision.

## Alternatives considered

### Plain files and an in-memory index

Rejected for this step. Files preserve raw XML well, but provision lookup,
revision keys, and ranked full-text search would be reimplemented in the CLI.
Raw XML is still stored as files beside SQLite.

### PostgreSQL

Rejected for the minimal version. PostgreSQL is a stronger candidate for a
later multi-user or multi-source service, but it requires a running server and
does not improve the first local evaluation loop. Japanese full-text search in
PostgreSQL would also need an extra tokenizer or extension.

### Application-side morphological analysis

Rejected for v1. A Japanese analyzer would add a heavy dependency and a
language-specific component to the first search path. Trigram FTS5 is
sufficient to measure the baseline.

### Vector search

Deferred. The plan for v1 search is full text plus issue triggers, with a
reference graph and vectors later. Embeddings must not be treated as
authoritative legal text.

## Consequences

- The repository gains a rebuildable local database, not a published dataset.
- Search quality depends on FTS5 trigram behaviour and on the separately
  maintained issue catalogue.
- Historical point-in-time evaluation is incomplete until `sync` stores the
  revisions selected by each case `as_of`.
- Supplementary provisions, enforcement regulations, and guidelines are out of
  the first index.
- Replacing SQLite later requires a migration of schema and FTS, but not a
  change to path grammar or evaluation metrics.

## Legal-data and provenance implications

- Every provision row must retain the source document hash, request URL,
  retrieval time, and source revision identifier.
- Search snippets and ranking scores are derived outputs.
- Issue matches are catalogue links, not findings that a provision applies.
- e-Gov XML is an official-source representation, not the Official Gazette
  artifact.
- Local storage of retrieved XML for development and evaluation does not by
  itself authorize public redistribution of a generated dataset.

## Jurisdiction neutrality

SQLite, FTS5, and the evaluation runner are core infrastructure. e-Gov URLs,
XML element names, law identifiers, and the `JP` profile reference remain in
the source adapter. The path grammar is an OLK evaluation convention aligned
with the first source XML; other adapters must map their native locators onto
documented OLK paths or keep a source-native locator beside them.

The trigram tokenizer is language-agnostic. A later jurisdiction with
whitespace-delimited text can keep the same store and change only query
analysis.

## Reversibility and migration notes

The database is a cache of retrieved source snapshots plus derived provision
rows. It can be deleted and rebuilt with `olk sync`. A later move to files or
PostgreSQL can export the same provision keys, hashes, and raw XML paths.

If FTS5 trigram ranking proves inadequate, the inverted index can be replaced
without changing stored source documents.
