---
status: accepted
date: 2026-07-29
last-reviewed: 2026-07-29
---

# ADR 0002: Define Legal Material Version Semantics

## Status

Accepted.

## Date

2026-07-29.

## Context

[ADR 0001](0001-separate-legal-materials-from-source-documents.md) established
`LegalMaterial` as stable identity, `LegalMaterialVersion` as an identified
state, and `SourceDocument` as retrieved evidence.

The word `version` can still conflate several independent changes:

- Substantive amendment or official correction
- Language or translation
- XML, HTML, PDF, or another serialization
- Repeated retrieval
- Consolidated presentation
- Commencement, expiration, or another change in legal effectiveness

Treating every change as a version would create false legal history. Restricting
versions to amendment acts alone would omit other official changes, including
corrigenda, corrected judgments, and formally revised guidance.

## Decision

OLK will retain the name `LegalMaterialVersion`.

A `LegalMaterialVersion` is an officially recognizable content state of the
same `LegalMaterial`. Version identity is independent from:

- Language expression
- Serialization or media format
- Source-document identity
- Retrieval event
- Consolidated presentation that does not establish a distinct official content
  state
- Effectiveness, applicability, commencement, or expiration without a content
  change

A new version may be created when:

- An amendment changes the affected material's content.
- An official correction or corrigendum establishes corrected content.
- A court or tribunal issues a corrected, amended, revised, or superseding form
  of the same decision or order.
- Guidance or similar material is formally revised while retaining the same
  material identity.
- An authoritative republication establishes a distinct official content state.

An amending, correcting, or repealing instrument is a separate
`LegalMaterial`. When it changes another material, the changed material may also
receive a new `LegalMaterialVersion`.

A source update does not prove that a version changed. Every version boundary
requires provenance for the authority or event that established the distinct
content state.

## Alternatives considered

### Rename the concept to `ContentVersion`

Rejected. The name is precise but less discoverable to users and duplicates the
legal-material context already supplied by the type. The definition and
invariants provide the required content boundary.

### Create versions only for legislative amendments

Rejected because official corrections, corrected decisions, formally revised
guidance, and some authoritative republications can establish distinct content
states without being ordinary legislative amendments.

### Create a version for every source change

Rejected because source formats, retrievals, website changes, and publisher
metadata do not necessarily change legal content.

### Include language and legal-state changes in version identity

Rejected because simultaneous official languages and partial commencement
would produce misleading sequential versions. Language expression and legal
state are independent axes.

## Consequences

- Version creation requires evidence of a distinct official content state.
- Content comparison or a changed hash can detect candidates but cannot alone
  establish legal-version identity.
- Language expressions, serializations, retrievals, consolidations, and legal
  state require separate models or relationships.
- Point-in-time queries must combine content version with effective and
  applicability data.
- Source adapters must distinguish publisher updates from legally meaningful
  content changes.
- Different jurisdictions may use different authoritative events to establish
  a version boundary.

## Legal-data and provenance implications

- Every version boundary records the authority, event, source, and relevant
  dates supporting it.
- Original source documents remain preserved when normalized content is
  unchanged.
- Conflicting official sources must remain visible rather than being silently
  collapsed.
- Official correction and unofficial publisher repair must be distinguishable.
- Derived consolidations must identify every source version and transformation
  on which they depend.

## Jurisdiction neutrality

The model does not define amendment, correction, republication, or
commencement through one country's procedure. Jurisdiction profiles specify
which events can establish an official content state and how their legal effect
is determined.

The core invariant is limited to the distinction between content identity,
representation, evidence, and legal state.

## Reversibility and migration notes

No persisted schema exists, so adoption has no current data migration cost.

Separate expression, consolidation, and legal-state concepts can be introduced
without renaming `LegalMaterialVersion`. If future evidence shows that one kind
of official variant cannot fit the content-state model, it can be represented
through a typed relationship without changing stable material identities.
