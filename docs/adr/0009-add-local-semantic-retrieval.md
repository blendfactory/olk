---
status: accepted
date: 2027-01-01
last-reviewed: 2027-01-01
---

# ADR 0009: Add Local Semantic Retrieval

## Status

Accepted for the minimal search implementation. The maintainer asked for
semantic retrieval to close the surface-wording gap measured in the first
baseline, and for the model, storage, and ranking choices to be recorded here.

## Date

2027-01-01.

## Context

[ADR 0008](0008-use-sqlite-for-minimal-provision-search.md) selected SQLite,
FTS5 trigram search, and issue-trigger matching. The first evaluation showed
that specification-style queries often miss gold provisions when the issue
triggers use different everyday wording. Full-text search alone retrieved none
of the gold `must` provisions, because the evaluation scenarios deliberately
avoid statutory language.

The next step is a local semantic retriever that can match paraphrases without
editing the issue catalogue or the evaluation cases.

Search hits remain evidence candidates. Embeddings and ranking scores are not
authoritative legal text.

## Decision

### Model

OLK uses `cl-nagoya/ruri-v3-310m` as the default embedding model. The runtime is
`fastembed` and ONNX Runtime. Built-in multilingual models remain selectable
with `olk sync --model`.

The default was changed after a local comparison on the development set and
holdout v1. `ruri-v3-310m` raised must recall relative to
`intfloat/multilingual-e5-base`. `intfloat/multilingual-e5-large` and
`BAAI/bge-m3` did not. The comparison is recorded in
`eval/results/2027-01-01-embedding-models.md`.

`ruri-v3-310m` is chosen as the current default because:

- It is open-weight and Apache-2.0 licensed.
- It can run locally from an ONNX export plus the original tokenizer.
- Official retrieval prefixes are `検索クエリ: ` and `検索文書: `.
- The current corpus and evaluation queries are Japanese.

The model is a retrieval component, not a core schema assumption. A later
jurisdiction can select `intfloat/multilingual-e5-base` or another recorded
model. `fastembed` does not ship Ruri, so OLK loads the Apache-2.0 ONNX file
from `onnx-community/ruri-v3-310m-ONNX` and the tokenizer files from
`cl-nagoya/ruri-v3-310m`. The selected model name, dimension, and runtime crate
version are stored in SQLite.

The model files are cached under `.olk/models/`, which is gitignored. `olk sync`
may download the model. Later `search` and `eval` runs use the cache only.

### What is embedded

Two passage collections are embedded and stored:

- Each issue as `title`, `summary`, and `triggers`
- Each stored provision as caption plus provision text

The user query is embedded as a query. Issue vectors and provision vectors are
derived indexes. They can be rebuilt from the catalogue and the stored
provision text.

### Storage and similarity

Vectors are stored as little-endian `f32` blobs in the same SQLite database as
the provision rows. Similarity is brute-force cosine in Rust.

`sqlite-vec` was preferred if it stayed simple. The current corpus is about
1,700 provision rows and fewer than 100 issues, so an exact scan is cheap and
avoids loading a SQLite extension beside the bundled `rusqlite` build. The blob
schema can later be copied into a `sqlite-vec` virtual table without changing
the embedding model or the evaluation metrics.

### Hybrid ranking

Search builds up to four ranked lists:

1. FTS5 provision hits
2. Issue-trigger matches expanded to their catalogue provisions
3. Issue-vector matches expanded to their catalogue provisions
4. Provision-vector hits

The lists are combined with reciprocal rank fusion:

```text
score(d) = Σ 1 / (60 + rank_i(d))
```

Issue expansion uses the same provision links and parent-child scoring as
ADR 0008. By default a matched issue expands every linked provision, and a
parent match also expands its children. `--issue-expand-cap` and
`--child-own-threshold` remain available as optional ranking controls.
`--no-fts`, `--no-issues`, and `--no-vector` disable each signal so ablations
can be measured. `--no-issues` disables trigger matching only. Vector issue
matching is part of `--no-vector`.

## Alternatives considered

### sqlite-vec as the first vector index

Deferred. It is a better fit once the corpus grows, but it adds extension
loading and version coupling for no retrieval benefit at the current size.

### Remote embedding APIs

Rejected. Query-time network access would make evaluation less reproducible and
would send specification text to a third party.

### Edit issue triggers to cover missed paraphrases

Rejected for this step. Changing `issues/` or `eval/cases/` to raise scores
would overfit the evaluation set. Catalogue gaps are recorded in the results
instead.

### Use vectors as the only ranker

Rejected as the default. The first baseline showed that issue links carry most
of the current recall. Vectors are an additional signal, not a replacement.

## Consequences

- `olk sync` now downloads and caches the embedding model and writes vectors.
- Search and evaluation become slower on first model load, then run locally.
- Ablation flags make it possible to measure each signal separately.
- A model change requires re-embedding and a new provenance row.
- Semantic hits can retrieve provisions that share no surface wording with the
  query. Those hits still need source citation and human review.

## Legal-data and provenance implications

- Embeddings are derived artefacts. Each vector row records the model name,
  dimension, and runtime version.
- Provision vectors remain tied to stored provision rows and therefore to the
  source document hash and request URL.
- Issue vectors are derived from the OLK issue catalogue, not from official
  legal text.
- Ranking scores must not be presented as legal conclusions.

## Jurisdiction neutrality

The embedding runtime, blob storage, cosine scan, and reciprocal rank fusion
are core infrastructure. Japanese text is an input language, not a core schema
assumption. A later jurisdiction can reuse the same path with another
multilingual or language-specific model recorded in the same provenance table.

## Reversibility and migration notes

Vectors can be deleted and rebuilt with `olk sync`. Replacing the default
model requires a new embedding pass and a new model record. Search loads the
model name stored with the vectors. Moving from blobs to `sqlite-vec` is a storage change only.
Disabling `--no-vector` restores the ADR 0008 ranking inputs, now fused by
reciprocal rank rather than the earlier weighted sum.
