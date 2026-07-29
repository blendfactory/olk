---
status: draft
last-reviewed: 2026-07-29
---

# Architecture Overview

## Established constraints

- OLK is open, verifiable, and versioned legal knowledge infrastructure.
- Production implementation will use Rust and will not require a Python
  runtime.
- The core must not directly encode concepts specific to one country,
  territory, legal system, or jurisdiction.
- Japan is the first reference jurisdiction, not the limit of the product
  scope.
- Source-specific behavior belongs behind adapters.
- Normalized and derived information must remain traceable to original source
  material.
- AI output and search results are not authoritative legal records.
- OLK does not provide legal advice or final determinations of legality.

## Conceptual boundary

The initial conceptual direction is:

```text
original source
      |
source adapter
      |
source document + provenance
      |
normalized legal document and versions
      |
read APIs or versioned data packs
```

This is a direction, not an accepted detailed schema.

## Separation of concerns

- The core represents concepts that can be shared across jurisdictions.
- Jurisdiction extensions represent legal-system-specific concepts.
- Source adapters handle publisher protocols and source formats.
- Persistence preserves original material and normalized representations.
- Read interfaces expose verifiable records to independent consumers.

## Open architecture questions

- The precise boundary of the jurisdiction-neutral core.
- The common schema and its relationship to existing standards.
- Original-material storage and persistence.
- Identity and version semantics.
- Effective-time representation, including partial commencement and
  retrospective effect.
- Adapter input and output contracts.
- API and data-pack versioning.
- Machine-readable licensing and reuse metadata.

Each durable answer should be recorded as an ADR before implementation.
