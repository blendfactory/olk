---
status: accepted
date: 2026-07-29
last-reviewed: 2026-07-29
---

# ADR 0005: Model Consolidation as a Derived Expression

## Status

Accepted.

## Date

2026-07-29.

## Context

[ADR 0002](0002-define-legal-material-version-semantics.md) established that a
`LegalMaterialVersion` is an officially recognizable content state, while a
consolidated presentation does not create a version merely by combining
existing content and changes. [ADR 0003](0003-derive-legal-state-from-sourced-effects.md)
also separates legal effect from content identity, and
[ADR 0004](0004-separate-language-expressions-from-content-versions.md)
separates linguistic realization from content versions.

A consolidation presents a legal material as readable text after applying
amendments, corrections, commencements, or other changes for a defined temporal
and legal scope. It may be produced by an authoritative institution, an
official editorial service, a third party, or OLK. Its legal status varies
across jurisdictions and sources. For example, EUR-Lex states that its
consolidated texts are documentation tools without legal effect, while
official systems may nevertheless expose revised text for a requested date.

OLK therefore cannot assume:

- That a consolidation is a new legally recognized content version
- That publication by an official source makes consolidated text authentic
- That one current text applies uniformly to every provision, person, place, or
  proceeding
- That all known changes have commenced, apply to the requested scope, or can be
  incorporated without interpretation
- That source-provided and OLK-generated consolidations have the same authority

## Decision

OLK will model consolidation as a provenance-backed transformation that
produces an immutable `ConsolidatedExpression`.

A `Consolidation` records the transformation rather than legal-material
identity. It identifies:

- The subject `LegalMaterial`
- The base `LanguageExpression` or other identified input
- Applied changes and their supporting sources
- Pending, excluded, unapplied, or conflicting changes and the reason for each
- `as_of`, representing the legal time addressed
- `known_as_of`, representing the information cutoff
- The requested applicability scope
- The consolidation policy and method
- The producer and tool version, when applicable
- Complete provenance for inputs, decisions, and output

A `ConsolidatedExpression` is the immutable output of one consolidation. It
records its language, structured content, content hash, completeness, warnings,
authority assertions, and links to supporting `SourceDocument` records.

A consolidated expression is derived from one or more material versions and
legal-effect assertions; it is not a child version of `LegalMaterial`. It does
not become a `LegalMaterialVersion` merely because it is useful, current,
officially published, or produced for a particular date.

If an authoritative legal procedure adopts a new act, codification, recast,
republication, correction, or other officially recognizable content state,
that result is modeled as a `LegalMaterial` or `LegalMaterialVersion` according
to its legal identity. The fact that its drafting incorporated earlier changes
does not make it a consolidation in the OLK identity model.

### Consolidation policy

Each transformation uses an explicit `ConsolidationPolicy`. The policy records
how the producer handles:

- Temporal basis and time-zone or precision assumptions
- Commencement and expiration
- Applicability scope
- Prospective and retrospective changes
- Partial or conditional effect
- Pending and not-yet-incorporated changes
- Conflicts, ambiguity, and missing source material
- Jurisdiction- or source-specific editorial rules

The neutral core defines the policy structure, not one universal set of legal
rules. Jurisdiction profiles and source adapters supply specific rules.

### Change application

Change application is recorded at the smallest reliably identifiable target,
such as a `ProvisionVersion`, rather than assuming that every change applies to
the whole material.

Each candidate change has a recorded disposition such as `applied`, `pending`,
`unapplied`, or `conflicting`. These labels are extensible and do not replace
the underlying sourced facts, reasons, or uncertainty.

AI or automated processing may propose mappings and transformed text, but it
must not silently fill gaps, resolve legal ambiguity, or upgrade derived output
to official or authentic status.

### Authority

Authority is represented through sourced assertions rather than a boolean.
Candidate classifications include:

- `authentic`
- `official-editorial`
- `official-reference`
- `unofficial`
- `olk-generated`
- `unknown`
- `disputed`

The vocabulary is extensible. Producer identity, publication source, production
method, and legal authority remain separate dimensions.

## Alternatives considered

### Treat every consolidated text as a material version

Rejected because an editorial combination may not establish a legally
recognized content state and may vary by date, scope, knowledge cutoff, and
method.

### Store consolidation only as a source document

Rejected because retrieved bytes do not describe the transformation, applied
changes, temporal query, completeness, or editorial decisions.

### Store one mutable current text

Rejected because it loses historical reproducibility, knowledge-time
distinctions, unresolved changes, and provenance.

### Infer authority from an official publisher

Rejected because an official service may explicitly publish a non-binding
documentation aid, and different outputs from the same publisher may have
different legal status.

### Apply all known amendments automatically

Rejected because enactment, commencement, applicability, retrospective effect,
and editorial incorporability are distinct questions.

## Consequences

- Consumers can reproduce and compare consolidations by legal time, knowledge
  time, scope, policy, and producer.
- Official-source and OLK-generated consolidated texts share a common model
  without sharing an assumed authority.
- A material may have several valid consolidated expressions for different
  scopes or editorial policies.
- APIs must expose omissions, pending changes, conflicts, completeness, and
  warnings rather than presenting every output as definitive current law.
- Consolidation requires provision-level identifiers or documented fallback
  mappings where reliable identifiers are unavailable.
- Storage and caching can deduplicate immutable outputs by content hash while
  retaining distinct transformation provenance.

## Legal-data and provenance implications

- Every applied textual change must link to its source, target, disposition,
  and transformation evidence.
- Consolidated quotations must identify the consolidated expression and allow
  navigation to the underlying source expressions and change instruments.
- `as_of` and `known_as_of` must remain visible and must not be collapsed into
  one timestamp.
- Unknown, partial, disputed, and prospective results remain representable
  without invented text.
- Machine-generated mappings and text remain derived assertions with method,
  tool, confidence, and review provenance.

## Jurisdiction neutrality

The core describes a transformation, its inputs, temporal query, policy,
output, and provenance. It does not prescribe which legal events alter text,
when changes apply, or whether a publisher's consolidation has legal force.
Those determinations belong to sourced assertions, jurisdiction profiles, and
source-specific adapters.

This accommodates systems that provide point-in-time revised text, systems
that publish non-binding consolidated documentation, and systems that provide
only original and amending materials.

## Reversibility and migration notes

No persisted schema or public API exists, so adoption has no current migration
cost.

Authority classifications, change dispositions, and policy fields may evolve
as extensible vocabularies without changing the separation between material
versions and derived consolidated expressions. If evidence later establishes
that a particular output is an authoritative content state, it can be mapped to
a material version while retaining its consolidation provenance.

## References

- [EUR-Lex: What is consolidation?](https://eur-lex.europa.eu/content/online-learning/eurlex-content/what-is-consolidation-transcript-en.pdf)
- [EUR-Lex: Consolidated text example and legal notice](https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=celex%3A02013R0216-20240314)
- [Council of the European Union: Report on access to law](https://eur-lex.europa.eu/legal-content/EN/TXT/PDF/?uri=CELEX%3A52015XG0324%2801%29)
- [e-Gov Law API Version 2 documentation](https://laws.e-gov.go.jp/api/2/redoc/)
