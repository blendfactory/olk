---
status: accepted
date: 2026-07-29
last-reviewed: 2026-07-29
---

# ADR 0001: Separate Legal Materials from Source Documents

## Status

Accepted.

## Date

2026-07-29.

## Context

OLK needs stable identities and versions for legislation, decisions,
administrative guidance, treaties, and other legal material. It must also
preserve the files and records retrieved from publishers.

The term `LegalDocument` can refer to several different things:

- A continuing legal identity
- A version effective at a particular time
- A language or human-readable representation
- Retrieved XML, HTML, PDF, or other source evidence
- A publication containing several legally distinct materials

These meanings cannot safely share one core identity. A source document may
contain several legal materials, while one legal-material version may be
represented by several source documents, formats, or languages.

OLK initially focuses on primary and quasi-primary material produced by public
authorities or legal processes. Scholarship, commentary, journalism, and
general explanatory works are useful but have different authority, provenance,
and product-scope implications.

## Decision

OLK will use three independent modelling axes:

```text
identity:    LegalMaterial -> LegalMaterialVersion
legal role:  instrument / decision / guidance / other
evidence:    SourceDocument -> Provenance -> LegalMaterialVersion
```

`LegalMaterial` is the stable identity for primary or quasi-primary material
produced by a public authority or through a legal process.

`LegalMaterialVersion` is an identified content state of a legal material. Its
semantics are refined by
[ADR 0002](0002-define-legal-material-version-semantics.md).

`LegalInstrument` is a legal role or classification and is not the universal
identity for all legal material. Decisions and guidance may use other roles.
Jurisdiction-specific instrument kinds remain extensible.

`SourceDocument` represents material retrieved from a source together with its
provenance and integrity evidence. Relationships between source documents and
legal-material versions may be many-to-many.

`LegalDocument` will not be used as a core model concept. Human-facing prose
should use it only when no model-level distinction is intended.

The initial `LegalMaterial` scope excludes scholarship, commentary, journalism,
and general explanatory works. OLK may introduce a separate
`SecondaryMaterial` concept later.

## Alternatives considered

### Use `LegalDocument` as the universal identity

Rejected because it conflates legal identity, version, representation, and
retrieved evidence.

### Model `LegalMaterial`, `LegalInstrument`, and `LegalDocument` as a strict hierarchy

Rejected because legal role and documentary representation are independent
dimensions. A decision is legal material but is not necessarily an instrument,
and a publication can represent several materials.

### Include primary and secondary material under one initial identity

Rejected for the initial scope. Secondary works have different authority,
licensing, citation, and provenance characteristics. A future relationship can
connect them without weakening the primary-material boundary.

## Consequences

- APIs and schemas will use `LegalMaterial` and `LegalMaterialVersion` rather
  than `LegalDocument` and `LegalDocumentVersion`.
- Source adapters must preserve source-document identity independently from
  normalized legal-material identity.
- The source-to-material relationship must support many-to-many mappings.
- Material kind or legal role must be extensible rather than a universal closed
  enumeration.
- Secondary literature cannot be silently imported as `LegalMaterial`.
- Human-facing interfaces may use friendlier labels while retaining precise
  model concepts.

## Legal-data and provenance implications

- Every normalized material version must remain traceable to one or more source
  documents and their provenance.
- Source documents must remain identifiable even when parsing or normalization
  fails.
- A legal role or authority classification must identify its source and scope.
- Multiple representations must not be collapsed when differences may be
  legally or evidentially relevant.
- Excluding secondary material from the initial scope does not imply that it
  lacks value or legal relevance.

## Jurisdiction neutrality

The decision does not assume a country-level legal hierarchy, a universal list
of instrument kinds, or one relationship between publication and legal effect.
Jurisdiction profiles define local instrument, decision, guidance, and
publication concepts and map them to OLK concepts with explicit relationship
semantics.

## Reversibility and migration notes

The terminology is still early and no implementation or persisted schema exists,
so adoption has no data migration cost.

A future `SecondaryMaterial` identity can be added without changing the
`LegalMaterial` boundary. If later research shows that `LegalInstrument`
requires stronger shared invariants, it can evolve from a role into a dedicated
type while preserving material identities.
