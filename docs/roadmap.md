---
status: draft
last-reviewed: 2026-07-29
---

# Roadmap

The roadmap describes outcomes and decision gates rather than promising fixed
release dates.

## Phase 1: Foundations

- Establish project principles and canonical terminology.
- Define the documentation and ADR process.
- Decide the boundary of the jurisdiction-neutral core.
- Establish provenance and legal-data safety requirements.
- Code is licensed under Apache-2.0. The `issues/` and `eval/` datasets are
  licensed under CC BY 4.0. Documentation licensing follows the repository
  license section.

## Phase 2: Source and domain research

- Assess e-Gov Laws API Version 2 as the first candidate source.
- Document Japan as the reference jurisdiction without making it the core
  schema.
- Compare the proposed concepts against at least one materially different
  jurisdiction.
- Evaluate relevant interchange standards, including Akoma Ntoso.

## Phase 3: Architecture

- Define source-document and normalized-document boundaries.
- Define identities, versions, legal-effect events, applicability, and
  provenance.
- Define the source-adapter contract.
- Decide original-material storage and persistence.
- Document API and versioned data-pack boundaries.

## Phase 4: Reproducible MVP

- Fetch and preserve original source material.
- Record provenance and integrity metadata.
- Parse documents and provisions using deterministic fixtures.
- Manage versions, legal effects, and applicability.
- Detect source changes.
- Retrieve the version effective at a specified time.

## Phase 5: Interoperability

- Publish stable read interfaces.
- Add another source or jurisdiction to test portability.
- Document data licensing and redistribution metadata in machine-readable form.

## Outside the initial MVP

- Automated determinations of legality.
- AI-only legal conclusions.
- Embeddings or vector databases as the authoritative store.
- Bulk collection without confirmed permission.
- A large web interface.
- Simultaneous implementation of every jurisdiction.
