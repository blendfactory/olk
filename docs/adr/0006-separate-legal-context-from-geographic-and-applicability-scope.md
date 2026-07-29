---
status: proposed
date: 2026-07-29
last-reviewed: 2026-07-29
---

# ADR 0006: Separate Legal Context from Geographic and Applicability Scope

## Status

Proposed.

## Date

2026-07-29.

## Context

OLK needs vocabulary for identifying the legal context of material, describing
countries and legal systems, and representing territorial applicability. These
concerns are related, but they are not interchangeable.

A country is not always the unit within which one body of law, court hierarchy,
or set of applicability rules operates. A legal system may coexist with other
systems in the same country or operate across several countries. A territory
may be relevant to legal applicability without being a country or jurisdiction.
A jurisdiction may also have institutional or subject-matter dimensions that
cannot be reduced to geography.

The earlier glossary definition of `Jurisdiction` described territorial,
institutional, personal, and subject-matter scope. That boundary overlaps with
the `ApplicabilityRule` and query `scope` established by
[ADR 0003](0003-derive-legal-state-from-sourced-effects.md). Using one
`Jurisdiction` object for both a named legal context and every instance of
authority or applicability would conflate contextual identity with sourced,
time-dependent legal claims.

The design must support at least:

- Japan as a country and a reference legal context without assuming that every
  Japanese rule has one nationwide territorial or personal scope.
- The European Union as a legal context that is not a country and whose law can
  interact with member-state systems and differentiated territorial scope.
- England and Wales as a recognizable legal context whose relationship to
  countries, territories, institutions, and legal systems cannot be expressed
  by one universal containment rule.

## Decision

OLK will treat `Country`, `Jurisdiction`, `LegalSystem`, and `Territory` as
separate concepts with different responsibilities.

### Country

`Country` is contextual metadata for a political and geographic entity treated
as a country by an identified source or jurisdiction profile for a documented
purpose.

Country recognition, naming, subdivisions, and external identifiers are not
determined by the neutral core. A country does not define the default scope of
legal authority or applicability, and a country identifier must not substitute
for a jurisdiction or spatial-scope identifier.

`Country` will not be a first-class legal-domain identity in the neutral core.

### Jurisdiction

`Jurisdiction` is a named legal context used to organize and interpret legal
materials, institutions, authority assertions, and jurisdiction-specific
rules.

Jurisdiction identity does not by itself determine:

- Territorial, personal, institutional, or subject-matter applicability
- A country or territory
- A court hierarchy
- A legal system or body of law
- A language or citation system
- The competence of a particular institution

The neutral core may carry an opaque, extensible `JurisdictionRef` where a
record requires context. The referenced jurisdiction and its legal meaning are
defined in a jurisdiction profile. The core will not define a closed
jurisdiction-kind enumeration or universal jurisdiction hierarchy.

Specific assertions about adjudicative competence, institutional authority, or
applicability use explicit scope concepts or jurisdiction extensions rather
than overloading `Jurisdiction`.

### Legal system

`LegalSystem` is a contextual description of institutions, recognized sources
of law, procedures, interpretive practices, and legal traditions for a stated
scope and time.

A legal system does not align necessarily with one country, jurisdiction, or
territory. Broad classifications such as common law, civil law, religious law,
or mixed system are sourced or derived classifications, not universal core
facts.

Legal-system descriptions and their relationships belong in jurisdiction
profiles. When exposed as data, classifications must record provenance, scope,
time, classifier, and uncertainty. `LegalSystem` will not be a first-class
legal-domain identity in the neutral core.

### Territory

`Territory` is a geographic area referenced by an assertion about legal
authority or applicability. It does not itself assert sovereignty, ownership,
country status, jurisdiction, or legal effect.

Territorial identity, names, boundaries, and external geographic identifiers
may be time-dependent, overlapping, disputed, or uncertain. Those claims
require provenance and must not be inferred from a country or jurisdiction
identifier.

The neutral core may support an opaque spatial-scope reference in
`ApplicabilityRule`, `EffectPeriod`, and query scope. Concrete territory
records, boundary representations, and jurisdiction-specific geographic rules
belong in profiles or external referenced datasets.

### Relationships

Relationships among countries, jurisdictions, legal systems, and territories
are provenance-backed, time-scoped assertions rather than intrinsic fields or
one universal containment tree.

A relationship assertion must identify:

- Subject and object references
- An extensible relationship type
- The scope and time for which the assertion is made
- Its source or derivation provenance
- Unknown, disputed, or superseded status when applicable

Jurisdiction profiles define and interpret jurisdiction-specific relationship
types. Source-native codes and classifications remain documented in source
assessments.

## Alternatives considered

### Make country the root of every legal hierarchy

Rejected because supranational, subnational, shared, personal, and
subject-matter legal frameworks do not fit one country-based tree. It would
also turn political recognition choices into core legal-data assumptions.

### Treat jurisdiction as every kind of legal scope

Rejected because it conflates a reusable legal context with the sourced,
time-dependent applicability and authority scopes already separated by
ADR 0003.

### Treat territory as a property of jurisdiction

Rejected because jurisdictions may have non-territorial dimensions, several
territorial scopes, or changing and differentiated geographic application.
Territorial applicability may also vary by material or provision.

### Make legal system a closed core classification

Rejected because legal-family labels are descriptive, contested, and often too
broad to establish concrete legal rules. Multiple systems may coexist or
interact without forming one hierarchy.

### Omit all four concepts from shared interfaces

Rejected because normalized records and queries still need stable contextual
and spatial references. Opaque extensible references preserve interoperability
without embedding jurisdiction-specific semantics.

## Consequences

- Core records may reference a jurisdictional context without embedding the
  profile's legal rules.
- Applicability remains represented by sourced rules and explicit query scope,
  not inferred from jurisdiction or country identity.
- Geographic and political datasets can evolve independently from legal
  materials.
- Profiles can describe overlapping, historical, disputed, or cross-border
  relationships without forcing them into a tree.
- Consumers must resolve contextual references through jurisdiction profiles or
  referenced catalogs when they need human-readable details.
- Detailed identifiers, relationship vocabularies, and spatial
  representations remain future decisions.

## Legal-data and provenance implications

- Every country, territory, legal-system, authority, or applicability claim
  that can vary by source, time, or perspective retains provenance.
- External identifiers are mappings with an identified namespace and version;
  they are not treated as universal identity proofs.
- Disputed boundaries, recognition, classifications, and relationships remain
  expressible without OLK selecting an unsupported answer.
- A publisher's location or coverage label does not establish a jurisdiction,
  territory, or applicability rule.
- Derived legal-system classifications and geographic mappings remain
  distinguishable from source-stated facts.

## Jurisdiction neutrality

The decision gives the core only the reference and evidence structures required
for cross-jurisdiction use. It does not encode Japanese national organization,
EU and member-state relationships, the constitutional structure of the United
Kingdom, or another system as the universal model.

Japan, the European Union, and England and Wales can each have a jurisdiction
profile while retaining different relationships to countries, territories,
institutions, and legal systems. Their specific rules and classifications
remain in profiles and extensions.

## Reversibility and migration notes

No persisted schema or public API exists, so adoption has no current data
migration cost.

Opaque references can later be expanded into shared catalog interfaces without
changing legal-material identity. If future evidence supports a
jurisdiction-neutral invariant for a relationship or spatial representation,
it can be promoted into the core through a later ADR.

Moving country, legal-system, or territory detail into the core later would be
possible but should require evidence from multiple materially different
jurisdictions and an explicit replacement or amendment of this decision.

## Related decisions

- [ADR 0001: Separate Legal Materials from Source
  Documents](0001-separate-legal-materials-from-source-documents.md)
- [ADR 0003: Derive Legal State from Sourced
  Effects](0003-derive-legal-state-from-sourced-effects.md)
- [ADR 0004: Separate Language Expressions from Content
  Versions](0004-separate-language-expressions-from-content-versions.md)
