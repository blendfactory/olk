---
status: accepted
date: 2026-07-29
last-reviewed: 2026-07-29
---

# ADR 0004: Separate Language Expressions from Content Versions

## Status

Accepted.

## Date

2026-07-29.

## Context

[ADR 0002](0002-define-legal-material-version-semantics.md) established that
language differences do not create separate `LegalMaterialVersion` identities.
A model is still required for authentic multilingual material, official and
unofficial translations, corrected translations, mixed-language texts, and
cross-language alignment.

Jurisdictions treat language authority differently. EU institutions publish
legislation across multiple official languages, and the European Commission
states that language versions of EU law have the same legal effect. By
contrast, the Japanese Law Translation Database System states that its
translations are not official texts and that the original Japanese texts have
legal effect.

OLK therefore cannot assume:

- One original or primary language
- A hierarchy in which every other language is a subordinate translation
- That publication by a public authority makes a translation authentic
- That two language expressions align provision-by-provision
- That language, file format, and legal authority are one dimension

## Decision

OLK will introduce `LanguageExpression` as an immutable linguistic realization
of one `LegalMaterialVersion` in one or more identified languages.

A material version may have multiple language expressions, including multiple
equally authoritative expressions. A language expression may be represented by
multiple `SourceDocument` records and formats. One source document may also
contain multiple expressions.

OLK will not require one expression to be marked as the original. It will
preserve normalized language identifiers and source-native language labels.
Selection of a language-tag standard remains a separate decision.

Legal authority is represented by a provenance-backed
`LanguageExpressionAuthority` assertion for a jurisdiction and scope. Candidate
classifications include:

- `authentic`
- `equally-authentic`
- `official-non-authentic`
- `authorized-translation`
- `unofficial-translation`
- `unknown`
- `disputed`

The classification vocabulary is extensible and not a closed universal
enumeration. Publication by an official source does not by itself establish
authenticity.

Authority is independent from production method. Production metadata may
describe original or parallel drafting, human translation, machine translation,
mixed production, or an unknown method without determining legal status.

Language expressions are immutable. A corrected or revised non-authentic
translation creates a new expression linked through `supersedes` and does not
create a new material version. A legally effective correction to authentic text
may establish a new `LegalMaterialVersion` under ADR 0002.

Cross-language correspondence is represented through `ExpressionAlignment`.
Alignment can be one-to-one, one-to-many, many-to-one, or absent. Every
alignment records method, provenance, and uncertainty. AI- or machine-derived
alignment is not official without separate evidence.

Quotations and downstream assertions must retain the language expression and
source document from which the quoted text was obtained. OLK will not silently
replace source text using translation or language fallback.

## Alternatives considered

### Create a material version for each language

Rejected because simultaneously authoritative languages would appear as
sequential or competing content versions and would fragment one legal state.

### Require one original expression and model all others as translations

Rejected because some legal materials have several equally authentic language
expressions and may be drafted in parallel.

### Store authority as `is_official`

Rejected because official publication, authenticity, equal legal validity,
authorization, and reference-only translation are distinct claims.

### Store language only on source documents

Rejected because the same linguistic content may appear in multiple formats,
and one source document may contain several languages or materials.

### Treat translation alignment as identity

Rejected because legal structures and meaning do not always align one-to-one,
and inferred alignments carry uncertainty.

## Consequences

- Language selection does not change `LegalMaterialVersion` identity.
- APIs must expose language expression, authority, and provenance explicitly.
- No implicit original-language or preferred-language hierarchy exists in the
  neutral core.
- Translation revision history is represented through immutable expression
  relationships.
- Official correction of authentic text remains distinguishable from
  correction of a reference translation.
- Search indexes and generated translations must identify the expression or
  source from which they derive.
- Cross-language provision navigation requires explicit alignments rather than
  shared identifiers alone.

## Legal-data and provenance implications

- Every expression and authority assertion remains traceable to supporting
  sources.
- Source-native language labels are preserved even when normalized identifiers
  are added.
- Conflicting authority claims remain visible as sourced assertions.
- Human, machine, mixed, and unknown production methods remain distinguishable.
- Generated translations and alignments are derived data and cannot replace
  authentic source expressions.

## Jurisdiction neutrality

The model supports both multilingual regimes with several equally valid texts
and regimes in which government-provided translations are non-authentic
reference material. It does not encode one country's language hierarchy in the
core.

Jurisdiction profiles define authority classifications, official-language
rules, and the legal effect of corrections. Source assessments document how a
publisher labels and distributes each expression.

## Reversibility and migration notes

No persisted schema or public API exists, so adoption has no current migration
cost.

The language-tag standard, detailed authority vocabulary, and alignment schema
can evolve without changing legal-material or content-version identity.

## References

- [European Commission: Translation at the European Commission](https://translation.ec.europa.eu/languages-and-translation-european-commission/translation-european-commission_en)
- [Japanese Law Translation Database System: Terms of Use](https://www.japaneselawtranslation.go.jp/en/index/terms)
