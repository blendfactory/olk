---
status: active
last-reviewed: 2026-07-29
---

# Jurisdiction Profile Template

Use this template to document a named legal context without treating it as
equivalent to a country, territory, legal system, government, court, or source.
Remove instructional text that is not needed in the completed profile, but keep
the sections that record identity, scope, provenance, uncertainty, and open
questions.

Profiles describe jurisdiction-specific facts, interpretations, and extension
requirements. They do not redefine neutral OLK concepts. Source protocols,
formats, licensing, and collection constraints belong in a source assessment.

The template implements the boundary established by
[ADR 0006](../adr/0006-separate-legal-context-from-geographic-and-applicability-scope.md)
and the sourced applicability model established by
[ADR 0003](../adr/0003-derive-legal-state-from-sourced-effects.md).

## Profile metadata

Replace this example front matter in the completed profile:

```yaml
---
status: draft
last-reviewed: YYYY-MM-DD
---
```

Record:

- A stable profile identifier in an identified namespace
- The preferred English label
- Source-language labels and scripts
- Alternative or historical labels, without treating them as identical unless
  the relationship is supported
- The temporal scope covered by the profile
- The profile authors or maintainers
- The evidence cutoff or `known_as_of` date

Do not derive identity from a country code, publisher code, domain name, or
current display label.

## Purpose and boundaries

State:

- The use cases supported by the profile
- The legal context that the profile describes
- What the profile intentionally excludes
- Whether the profile covers current, historical, or both kinds of material
- Known limits on territorial, institutional, personal, or subject-matter
  coverage

Explain why this is a useful named legal context. Do not imply that profile
identity determines the applicability of every material associated with it.

## Identity and references

Document the proposed `JurisdictionRef` using an opaque namespace and local
identifier:

```text
namespace: <identifier namespace>
identifier: <stable local identifier>
```

List external identifiers as sourced mappings, not as universal identity
proofs.

| Namespace | Identifier | Relationship | Valid from | Valid until | Source | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `<namespace>` | `<value>` | `exact`, `broader`, `narrower`, `related`, or `source-representation` | unknown | unknown | `<citation>` | draft |

Explain changes of identity, continuity, succession, division, or merger
explicitly. Preserve disagreement or uncertainty rather than selecting an
unsupported identity.

## Context relationships

Describe relationships to countries, territories, legal systems, and other
jurisdictions as assertions. Do not use one containment tree as the default
model.

| Subject | Relationship type | Object | Scope | Valid from | Valid until | Provenance | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `<ref>` | `<extensible type>` | `<ref>` | `<documented scope>` | unknown | unknown | `<citation>` | asserted, disputed, unknown, or superseded |

For each relationship type, define its meaning in this profile. Distinguish a
source-stated relationship from OLK normalization or later analysis.

### Countries

Document country relationships only when they are relevant and supported.
Country association does not establish jurisdiction identity or applicability.

### Territories and spatial scope

Document referenced geographic areas, identifiers, boundary sources, temporal
precision, and disputes. Do not infer sovereignty, jurisdiction, or legal
effect from geometry or a country relationship.

Territorial applicability belongs in sourced applicability rules for the
relevant material or provision. This section documents context and reusable
references, not one default territory for all law.

### Legal systems

Describe concrete institutions, recognized sources of law, procedures, and
interpretive practices before applying broad legal-family labels.

Record common law, civil law, religious law, customary law, mixed system, and
similar labels as sourced or derived classifications with:

- Classifier
- Classification vocabulary
- Scope
- Valid time
- Evidence
- Method
- Uncertainty or disagreement

## Institutions and authority

Identify relevant legislatures, executives, courts, tribunals, regulators, and
other bodies. Keep institution identity separate from claims about competence,
hierarchy, binding authority, or territorial reach.

For each authority assertion, record:

- Subject institution
- Authority or competence being asserted
- Material, person, territory, subject matter, proceeding, or other scope
- Valid time
- Supporting source
- Whether the assertion is source-stated, normalized, or derived
- Unknown, conditional, disputed, or superseded status

Do not convert a publisher's location or coverage label into an authority
assertion.

## Sources and hierarchy of law

Describe recognized sources and relevant hierarchy or priority rules. Treat
hierarchy, authority, and binding effect as scoped assertions rather than
properties inferred from material kind alone.

Link each provider or dataset to its assessment under
[`docs/sources/`](../sources/README.md). Do not duplicate API, format,
collection, or licensing analysis here.

## Legal-material kinds

List jurisdiction-specific kinds for legislation, decisions, administrative
guidance, treaties, and other material. Map them to OLK concepts only when the
relationship is supportable.

| Local concept | Source-language term | OLK concept | Mapping relationship | Scope | Evidence | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `<local kind>` | `<original term>` | `<OLK concept or none>` | `exact`, `broader`, `narrower`, `related`, or `no-equivalent` | `<scope>` | `<citation>` | draft |

Preserve a `no-equivalent` result when normalization would remove legally
relevant meaning.

## Legal events and time

Document jurisdiction-specific meanings and procedures for:

- Enactment
- Promulgation
- Publication
- Commencement or entry into force
- Application
- Suspension and resumption
- Repeal, expiration, annulment, or revival
- Amendment, correction, and authoritative republication

Keep event occurrence, legal effect, source update, retrieval, `as_of`, and
`known_as_of` times distinct. Identify which events can establish a
`LegalMaterialVersion` and which only affect legal state.

## Applicability

Describe how territorial, personal, subject-matter, event-based, procedural,
and other applicability conditions are expressed.

For each condition considered safe to structure, document:

- The source text and citation
- The normalized field or extension identifier
- Its temporal and material scope
- Exceptions and dependencies
- Precision and uncertainty
- Whether evaluation requires external facts or legal interpretation

Preserve source text when a condition cannot be represented safely. Do not
claim that every applicability rule is machine-executable.

## Courts, cases, and authority

Describe court and tribunal structures without making one hierarchy universal.
Keep a case or decision separate from assessments of precedent, persuasive
weight, binding effect, review status, or citation treatment.

Every authority assessment must identify its jurisdictional, institutional,
temporal, and subject-matter scope and supporting provenance.

## Languages and expressions

Document official-language rules, authentic texts, reference translations, and
correction practices. Do not assume one original language or infer authenticity
from publication by a public body.

Use the concepts established by
[ADR 0004](../adr/0004-separate-language-expressions-from-content-versions.md).
Preserve source-native language labels alongside any normalized identifiers.

## Citation practices

Describe jurisdiction-specific citation forms, identifiers, abbreviations, and
pinpoint conventions. Keep source-native citations and normalized or derived
citations distinguishable.

Do not place one jurisdiction's citation grammar or court abbreviations in the
neutral core.

## Required extensions

List concepts that cannot be represented safely by the neutral core.

For each proposed extension, state:

- The local concept and original terminology
- The use case requiring it
- Why existing core concepts are insufficient
- Its invariants
- Its relationship to core records
- Provenance requirements
- Unknown, disputed, partial, and historical states
- Portability observations from another jurisdiction

Do not promote an extension into the core without evidence of a shared
jurisdiction-neutral invariant and a separate architectural decision when the
change is durable.

## Provenance register

List the primary and authoritative sources supporting the profile.

| Source | Canonical URL | Publisher or authority | Source date or version | Retrieved at | Supports | Reuse notes |
| --- | --- | --- | --- | --- | --- | --- |
| `<title>` | `<URL>` | `<identity>` | unknown | `<timestamp>` | `<sections or assertions>` | `<policy or assessment link>` |

Preserve original source wording when translation would remove or distort legal
meaning. Add an English explanation separately.

## Conflicts, uncertainty, and omissions

Record:

- Conflicting official or authoritative sources
- Disputed identities, boundaries, classifications, or relationships
- Unknown or time-limited facts
- Gaps in primary-source coverage
- Normalizations that require review
- Derived conclusions and their methods

Do not silently choose one source claim or fill a missing legal attribute by
inference.

## Cross-jurisdiction review

Test the profile structure against at least one materially different
jurisdiction. At minimum, consider:

- A country-associated context such as Japan
- A non-country or multi-level context such as the European Union
- A context whose country, territory, and legal-system relationships are not
  one-to-one, such as England and Wales

Record which concepts transferred cleanly, which required extensions, and
which assumptions were rejected.

## Open questions

List unresolved modelling, identifier, sourcing, licensing, and review
questions. Do not present them as accepted decisions or completed work.
