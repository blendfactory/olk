---
status: active
last-reviewed: 2026-07-29
---

# Architecture Decision Records

Architecture decision records (ADRs) capture durable technical and domain
decisions, their context, considered alternatives, and consequences.

## Records

- [ADR 0001: Separate Legal Materials from Source Documents](0001-separate-legal-materials-from-source-documents.md)
  — Accepted.
- [ADR 0002: Define Legal Material Version Semantics](0002-define-legal-material-version-semantics.md)
  — Accepted.
- [ADR 0003: Derive Legal State from Sourced Effects](0003-derive-legal-state-from-sourced-effects.md)
  — Accepted.
- [ADR 0004: Separate Language Expressions from Content Versions](0004-separate-language-expressions-from-content-versions.md)
  — Accepted.
- [ADR 0005: Model Consolidation as a Derived Expression](0005-model-consolidation-as-a-derived-expression.md)
  — Accepted.
- [ADR 0006: Separate Legal Context from Geographic and Applicability
  Scope](0006-separate-legal-context-from-geographic-and-applicability-scope.md)
  — Accepted.
- [ADR 0007: Use Source-Role Evidence Chains for Japanese
  Legislation](0007-use-source-role-evidence-chains-for-japanese-legislation.md)
  — Accepted.
- [ADR 0008: Use SQLite for Minimal Provision
  Search](0008-use-sqlite-for-minimal-provision-search.md)
  — Accepted for the minimal search implementation.
- [ADR 0009: Add Local Semantic Retrieval](0009-add-local-semantic-retrieval.md)
  — Accepted for the minimal search implementation.
- [ADR 0010: Serve Search over Stdio MCP](0010-serve-search-over-stdio-mcp.md)
  — Accepted.

## Statuses

- `proposed`: under discussion and not yet binding.
- `accepted`: explicitly approved and currently applicable.
- `rejected`: considered but not adopted.
- `superseded`: replaced by a later ADR.

Only a maintainer or explicit user decision can move an ADR to `accepted`.

## Naming

Use a four-digit sequence and an English kebab-case title:

```text
0001-jurisdiction-neutral-core.md
0002-source-document-boundary.md
```

Numbers are never reused. A superseding ADR links to the earlier record, and the
earlier record links back to its replacement.

## Required sections

Every ADR contains:

- Title
- Status
- Date
- Context
- Decision
- Alternatives considered
- Consequences
- Legal-data and provenance implications
- Reversibility and migration notes

An ADR should describe one durable decision. Exploratory comparisons belong in
[`docs/research/`](../research/README.md) until a decision is ready to be
proposed.
