---
status: active
last-reviewed: 2026-07-29
---

# Open Legal Knowledge Documentation

This directory contains the design, decisions, research, and source assessments
for Open Legal Knowledge (OLK).

## Documentation map

- [Glossary](glossary.md): canonical meanings of OLK terms.
- [Roadmap](roadmap.md): project phases and intended outcomes.
- [Architecture](architecture/README.md): the current system design.
- [Architecture decision records](adr/README.md): durable decisions and their
  rationale, including the minimal SQLite search store.
- [MCP server](mcp.md): stdio tools for search, show, and issue lookup.
- [Sources](sources/README.md): assessments of legal-information providers and
  datasets.
- [Jurisdictions](jurisdictions/README.md): jurisdiction-specific legal
  structures and modelling considerations.
- [Research](research/README.md): investigations that have not yet become
  accepted decisions.

## Document responsibilities

```text
architecture   current design
adr            durable decisions and rationale
research       investigation before a decision
sources        characteristics and constraints of data providers
jurisdictions  characteristics of legal jurisdictions
```

A source and a jurisdiction are not interchangeable. For example, e-Gov is a
source, while Japan is a jurisdiction.

## Language

Repository documentation is written in English. Original legal material may
remain in its source language when translation would reduce accuracy. Add an
English explanation separately when needed.

## Status metadata

Documents whose accuracy or authority can change should begin with:

```yaml
---
status: draft
last-reviewed: YYYY-MM-DD
---
```

General documents use these statuses:

- `draft`: incomplete or awaiting review.
- `active`: currently applicable.
- `superseded`: replaced by a newer document.
- `archived`: retained for history but no longer maintained.

Architecture decision records use the statuses defined in
[the ADR index](adr/README.md).

## File naming

Use lowercase English kebab-case names, such as:

```text
jurisdiction-neutral-core.md
source-document-boundary.md
egov-laws-api-v2.md
```

Keep each document focused on one responsibility. Link to canonical definitions
and decisions instead of copying them.
