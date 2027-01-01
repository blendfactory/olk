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
normalized legal material and versions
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

## Legal-material boundary

OLK separates three independent axes:

```text
identity:    LegalMaterial -> LegalMaterialVersion
legal role:  instrument / decision / guidance / other
evidence:    SourceDocument -> Provenance -> LegalMaterialVersion
```

`LegalMaterial` is the stable identity for primary or quasi-primary material
produced by a public authority or legal process. During the initial scope, it
does not include scholarship, commentary, journalism, or general explanatory
works. A future `SecondaryMaterial` concept may represent those resources
without weakening the primary-material boundary.

`LegalInstrument` describes a legal role or classification of a
`LegalMaterial`; it is not a synonym for every legal material.
`SourceDocument` represents retrieved source evidence and may contain multiple
materials. A material version may also be evidenced by multiple source
documents.

`LegalMaterialVersion` represents an officially recognizable content state of
the same material. It is independent from language, serialization, retrieval,
and changes in effectiveness or applicability that do not change content. See
[ADR 0002](../adr/0002-define-legal-material-version-semantics.md).

Legal state is derived rather than stored as one authoritative mutable value:

```text
LegalEffectEvent
        +
EffectPeriod
        +
ApplicabilityRule
        +
as_of + known_as_of + scope
        |
LegalStateSnapshot
```

Events and periods may target an entire material version or an individual
provision version. Legal effect and applicability remain separate, and legal
time remains separate from the time at which OLK knew the supporting
information. See
[ADR 0003](../adr/0003-derive-legal-state-from-sourced-effects.md).

Language is another independent axis:

```text
LegalMaterialVersion
        |
LanguageExpression
        |
SourceDocument representations
```

A material version may have multiple equally authentic expressions and does not
assume one original language. Expression authority is a sourced assertion, not
a boolean inferred from the publisher. Revisions to non-authentic translations
create immutable successor expressions without changing the material version;
an official correction to authentic content may create a new material version.
Cross-language alignments are derived relationships with provenance and
uncertainty. See
[ADR 0004](../adr/0004-separate-language-expressions-from-content-versions.md).

Consolidation is a derived transformation, not another material-version axis:

```text
LanguageExpression + sourced changes + ConsolidationPolicy
                         |
       as_of + known_as_of + applicability scope
                         |
             ConsolidatedExpression
```

Each immutable consolidated expression records its producer, policy, applied
and unresolved changes, completeness, warnings, authority assertions, and
provenance. Official-source and OLK-generated outputs use the same model without
an assumed common legal authority. A codification, recast, correction, or
republication that legally establishes new content remains a
`LegalMaterial` or `LegalMaterialVersion`, not merely a consolidation. See
[ADR 0005](../adr/0005-model-consolidation-as-a-derived-expression.md).

The core does not use `LegalDocument` as a model concept because the term is
ambiguous between identity, version, representation, and retrieved artifact.
See [ADR 0001](../adr/0001-separate-legal-materials-from-source-documents.md).

## Scope vocabulary

[ADR 0006](../adr/0006-separate-legal-context-from-geographic-and-applicability-scope.md)
defines separate responsibilities for country, jurisdiction, legal system, and
territory:

- Country and legal-system descriptions remain contextual metadata outside the
  neutral legal-domain model.
- Core records may use an opaque, extensible jurisdiction reference, while
  jurisdiction profiles define its legal meaning.
- Territorial applicability uses explicit spatial-scope references in sourced
  applicability records and queries rather than being inferred from a country
  or jurisdiction.
- Relationships among these concepts are provenance-backed, time-scoped
  assertions rather than a universal containment hierarchy.

## Source-role evidence chains

Official status alone does not make source representations interchangeable.
For Japanese legislation,
[ADR 0007](../adr/0007-use-source-role-evidence-chains-for-japanese-legislation.md)
assigns different evidence responsibilities:

```text
Official Gazette       publication evidence
e-Gov Laws             operational structured text
National Archives      archival original evidence
Japanese Law Index     legislative-history index
```

Source selection is question-specific rather than one fixed priority ranking.
Every normalized or derived record retains the source document, evidence role,
scope, time, provenance, and unresolved conflicts. These Japanese sources and
role labels remain in the Japan profile and source adapters; the neutral core
provides only extensible evidence-role and provenance structures.

## Open architecture questions

- The common schema and its relationship to existing standards.
- Long-term original-material storage and persistence. The minimal search
  implementation uses SQLite, as recorded in
  [ADR 0008](../adr/0008-use-sqlite-for-minimal-provision-search.md).
- Language-tag and source-language-label standards.
- Detailed applicability-scope representation and jurisdiction extensions.
- Identifier and profile-resolution mechanisms for jurisdiction and spatial
  references.
- Adapter input and output contracts.
- API and data-pack versioning.
- Machine-readable licensing and reuse metadata.

Each durable answer should be recorded as an ADR before implementation.
