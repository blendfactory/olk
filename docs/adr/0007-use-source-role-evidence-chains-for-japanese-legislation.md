---
status: accepted
date: 2026-07-29
last-reviewed: 2026-07-29
---

# ADR 0007: Use Source-Role Evidence Chains for Japanese Legislation

## Status

Accepted.

## Date

2026-07-29.

## Context

OLK needs to acquire Japanese legislation efficiently while retaining evidence
of publication, text, revision history, and archival identity.

No single official service has the same role for every question:

- The Official Gazette is the publication mechanism for legislation and other
  materials within its legal scope.
- e-Gov Laws provides searchable, structured, revision-aware operational data.
- The National Archives of Japan preserves signed originals and other archival
  records.
- The National Diet Library's Japanese Law Index connects legislation to
  amendment history, bills, deliberation history, and underlying text sources.

Calling every one of these sources merely “official” would hide the different
claims that each source can support. Treating one source as universally
superior would also lose useful evidence and create false certainty when
sources differ, histories are incomplete, or representations have different
purposes.

[ADR 0001](0001-separate-legal-materials-from-source-documents.md) already
requires legal materials to remain separate from source documents.
[ADR 0002](0002-define-legal-material-version-semantics.md) requires evidence
for version boundaries, and
[ADR 0003](0003-derive-legal-state-from-sourced-effects.md) requires legal state
to be derived from sourced events rather than one mutable status.

The [e-Gov Laws API Version 2 source
assessment](../sources/egov-laws-api-v2.md) recommends conditional adoption as
the first operational source but does not treat e-Gov XML as the promulgated
artifact or as complete legal state.

## Decision

OLK will use a source-role evidence chain for Japanese legislation.

The initial roles are:

| Source | Evidence role | Primary use |
| --- | --- | --- |
| Official Gazette | `publication-evidence` | Evidence of promulgation or another official publication act within the Gazette's legal scope |
| e-Gov Laws | `operational-structured-text` | Search, structured text, source revisions, point-in-time retrieval, identifiers, and update detection |
| National Archives of Japan | `archival-original-evidence` | Preserved signed originals and archival records |
| Japanese Law Index | `legislative-history-index` | Discovery and connection of amendment history, bills, deliberation history, and underlying sources |

These are Japanese profile vocabulary, not a closed core enumeration. The
neutral core may represent an extensible evidence-role assertion with
provenance, scope, and time.

### Source-specific responsibilities

#### Official Gazette

For materials and periods within its legal scope, the Official Gazette is the
preferred evidence of the publication or promulgation act and the text
published through that act.

OLK will not assume that a later consolidated or structured representation is
the same source document as the Gazette publication.

#### e-Gov Laws

e-Gov Laws is the preferred operational acquisition source for structured
Japanese national legislation covered by its source assessment.

OLK may use it for:

- Initial structured XML acquisition
- Law and source-revision identifiers
- Revision discovery and exact source-revision retrieval
- Source `asof` text retrieval
- Update detection
- Attachments covered by the applicable terms and rights review

OLK will not infer from e-Gov publication alone that a representation is:

- The promulgated source artifact
- Complete back to enactment
- An OLK `LegalMaterialVersion`
- Universally applicable or currently in force
- Authentic for every legal purpose

#### National Archives of Japan

The National Archives is the preferred source for preserved signed originals
and archival records when those records are available.

An archival image or metadata record is separate from the Gazette publication,
e-Gov structured representation, and OLK normalization. It can support
historical identity and source comparison without becoming the operational
text used for every query.

#### Japanese Law Index

The Japanese Law Index is the preferred discovery and cross-reference source
for amendment history, affected legislation, bills, deliberation history, and
links to underlying texts.

Index metadata is evidence of the index's assertions and relationships. When a
claim materially depends on a linked bill, proceeding, Gazette item, or
archival record, OLK should preserve or cite the underlying source rather than
treating the index as a substitute for it.

### Question-specific source selection

OLK will select evidence by question rather than apply one universal source
precedence:

| Question | Preferred starting source | Required corroboration or fallback |
| --- | --- | --- |
| What text and metadata does e-Gov currently expose? | e-Gov Laws | Preserve the exact e-Gov response |
| What was officially promulgated or published? | Official Gazette | Archival original or issuing-authority evidence where needed |
| What signed original is preserved? | National Archives | Gazette and related archival metadata |
| What amendments or bills form the history? | Japanese Law Index | Underlying Gazette, bill, Diet record, or source text |
| What text did e-Gov expose at a source `asof` date? | e-Gov Laws | Do not convert directly into complete legal state |
| Why do two official representations differ? | Preserve both | Investigate publication, correction, revision, retrieval, and processing history |

### Evidence chain

The expected initial chain is:

```text
Official Gazette ───── publication evidence ────────────┐
e-Gov Laws ─────────── operational structured text ────┤
National Archives ──── archival original evidence ─────┼─> OLK provenance
Japanese Law Index ─── history index and source links ─┘       │
                                                               ▼
                                                  normalized or derived data
```

OLK may acquire e-Gov data before retrieving the other sources, but the missing
evidence links remain explicit.

### Conflicts and uncertainty

When official sources differ, OLK will:

1. Preserve each source document and retrieval independently.
2. Record the claim each source supports and its evidence role.
3. Keep publication, archival, source-update, retrieval, legal-effect, and
   query times distinct.
4. Determine whether the difference is a correction, amendment, consolidation,
   transcription, formatting change, source repair, incomplete history, or
   unresolved conflict.
5. Avoid silently choosing one text or overwriting earlier evidence.
6. Surface unresolved conflicts and their effect on normalized or derived data.

A source's institutional status does not automatically settle a claim outside
that source's documented role.

## Alternatives considered

### Use e-Gov as the sole authoritative source

Rejected because e-Gov is optimized for structured access and revision-aware
retrieval but is not the same artifact as the Official Gazette publication or
the signed original. Its history can also be incomplete.

### Use only the Official Gazette

Rejected because Gazette publication evidence does not provide the same
structured consolidated text, revision API, identifiers, update workflow, or
history navigation as e-Gov and the Japanese Law Index.

### Treat every official source as equivalent

Rejected because publication, archival preservation, operational text, and
indexing support different claims. Equivalence would obscure provenance and
authority.

### Define one fixed source-priority ranking

Rejected because the appropriate source depends on whether the question
concerns promulgation, archived originals, current structured text, amendment
history, or legal state.

### Normalize first and retain only citations

Rejected because citations cannot reproduce retrieved bytes, transformations,
source conflicts, or later changes to an official service.

## Consequences

- e-Gov remains the first operational source and adapter.
- Gazette and archival acquisition can be added independently without changing
  legal-material identity.
- Source documents require explicit evidence roles and relationships.
- A normalized record may depend on several official sources with different
  responsibilities.
- Missing Gazette, archive, or history evidence remains visible rather than
  blocking all e-Gov ingestion.
- High-assurance outputs can require a stronger evidence chain than exploratory
  search or indexing.
- Source conflict handling and evidence completeness become API and data-pack
  concerns.
- Each source requires its own assessment of access, licensing, retention, and
  redistribution.

## Legal-data and provenance implications

Every source document or assertion must record:

- Source and publisher identity
- Evidence role and the scope of the supported claim
- Canonical or exact retrieval URL
- Retrieval time and source update time when available
- Original bytes, content hash, byte length, and media type
- Source-native identifiers
- Applicable legal time and knowledge time
- Parser and transformation versions
- Rights, attribution, retention, and redistribution metadata
- Links to corroborating, conflicting, predecessor, or derived records
- Uncertainty, incompleteness, and review status

`publication-evidence` does not itself prove current applicability.
`archival-original-evidence` does not itself provide a current consolidated
text. `operational-structured-text` does not itself prove promulgated wording.
`legislative-history-index` does not replace the indexed source.

## Jurisdiction neutrality

The neutral core represents source documents, provenance, extensible evidence
roles, relationships, and uncertainty. It does not encode the Official Gazette,
e-Gov, the National Archives of Japan, or the Japanese Law Index as universal
institutions.

Other jurisdiction profiles may use different publication authorities,
consolidation services, archives, legislative-history systems, or evidence
chains. They are not required to reproduce Japan's four-source arrangement.

## Reversibility and migration notes

No persisted schema or public API exists, so acceptance has no current data
migration cost.

Evidence roles are extensible. A new Japanese source can be added without
changing legal-material identity or invalidating preserved records.

If later research shows that one source has a different legal or operational
role, OLK can revise its role assertions while retaining the source documents
and prior assessment history. Existing provenance must not be rewritten to
simulate the new understanding.

## Primary sources

All sources were checked on 2026-07-29.

- [Act on the Publication of the Official
  Gazette](https://laws.e-gov.go.jp/law/505AC0000000085)
- [Official Gazette](https://www.kanpo.go.jp/)
- [e-Gov Laws](https://laws.e-gov.go.jp/)
- [National Archives of Japan Digital Archive: signed
  originals](https://www.digital.archives.go.jp/fonds/3602556)
- [Japanese Law Index](https://hourei.ndl.go.jp/)
- [Japanese Law Index help](https://hourei.ndl.go.jp/help.html)
- [National Diet Proceedings Search
  System](https://kokkai.ndl.go.jp/)

## Related decisions

- [ADR 0001: Separate Legal Materials from Source
  Documents](0001-separate-legal-materials-from-source-documents.md)
- [ADR 0002: Define Legal Material Version
  Semantics](0002-define-legal-material-version-semantics.md)
- [ADR 0003: Derive Legal State from Sourced
  Effects](0003-derive-legal-state-from-sourced-effects.md)
- [ADR 0005: Model Consolidation as a Derived
  Expression](0005-model-consolidation-as-a-derived-expression.md)
