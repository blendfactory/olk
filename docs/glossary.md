---
status: draft
last-reviewed: 2026-07-29
---

# Glossary

This glossary defines OLK's canonical engineering vocabulary. It does not claim
to provide universal definitions of legal terms.

OLK uses these terms consistently in architecture, APIs, schemas, and project
documentation. Jurisdiction-specific meanings belong in jurisdiction profiles,
while field names and terminology imposed by a provider belong in source
assessments. Original legal terminology must be preserved when translation
would remove or distort meaning.

## Vocabulary layers

OLK separates three vocabulary layers:

```text
OLK core concept
    ├── jurisdiction-specific concept
    └── source-native term
```

### OLK core concept

A jurisdiction-neutral concept used by OLK itself. Core concepts should express
only the semantics required across the supported use cases.

### Jurisdiction-specific concept

A concept whose legal meaning depends on a jurisdiction, legal system,
institution, or body of law. Define it in the relevant jurisdiction profile and
map it to an OLK concept only when the relationship is supportable.

### Source-native term

A name, field, element, code, or classification used by a particular source.
Document it in the source assessment. A source-native term describes the
source's representation and is not automatically a legal concept.

## Mapping relationships

Mappings between vocabulary layers must state their relationship. Do not record
an unqualified translation as if it proved legal equivalence.

| Relationship | Meaning |
| --- | --- |
| `exact` | The concepts are equivalent for the documented scope. |
| `broader` | The target concept has a broader meaning than the source concept. |
| `narrower` | The target concept has a narrower meaning than the source concept. |
| `related` | The concepts are associated but neither equivalent nor in a clear containment relationship. |
| `source-representation` | The term is a source-specific representation of a concept or value. |
| `no-equivalent` | No safe equivalent has been established. |

Every mapping should identify its source, scope, and review status. An `exact`
mapping should be uncommon and supported by evidence.

## Entry format

Mature entries should contain:

```markdown
### Preferred term

**Category:** Core concept
**Status:** Draft

**Definition**

The meaning of the term within OLK.

**Invariants**

- Statements that must remain true.

**Not equivalent to**

- Terms that must not be treated as synonyms.

**Jurisdiction-specific notes**

Links to relevant jurisdiction profiles.

**Open questions**

- Unresolved modelling questions.
```

Entries may remain concise until their modelling implications have been
reviewed.

## 1. Scope and authority

### Country

**Category:** Context concept
**Status:** Draft

**Definition**

A political and geographic entity commonly treated as a country in the context
of a source or jurisdiction profile. OLK does not assume that country status can
be derived from one universal legal test.

**Invariants**

- A country is not the default unit of legal applicability.
- One country may contain multiple jurisdictions or legal systems.
- A legal framework may extend beyond or operate across country boundaries.
- Country identifiers must not replace jurisdiction identifiers.

**Not equivalent to**

- Jurisdiction
- Territory
- State or constituent unit
- Legal system
- Source

**Jurisdiction-specific notes**

Country naming, recognition, subdivisions, and external identifiers require
explicit sources and policies. They are not determined by the neutral core.

**Open questions**

- Which external identifier systems, if any, OLK should use for countries and
  territories.
- Whether `Country` belongs in the core domain model or only in contextual
  metadata.

### Jurisdiction

**Category:** Core concept
**Status:** Draft

**Definition**

A defined scope within which legal authority is exercised or a body of law is
applicable. The scope may be territorial, institutional, personal,
subject-matter based, or a documented combination of these.

**Invariants**

- A jurisdiction is identified independently from a country.
- Jurisdictions may overlap, contain other jurisdictions, or participate in
  supranational or shared legal frameworks.
- A source may publish material for multiple jurisdictions.
- A jurisdiction does not by itself determine a single court hierarchy,
  language, citation system, or body of law.
- Jurisdictional scope must be sourced rather than inferred from a publisher's
  location.

**Not equivalent to**

- Country
- Territory
- Legal system
- Government
- Source
- Court

**Jurisdiction-specific notes**

Profiles should explain how a jurisdiction is constituted, its relationship to
other jurisdictions, and which dimensions of authority the profile covers.

**Open questions**

- Whether territorial, institutional, personal, and subject-matter jurisdiction
  require separate concepts or typed dimensions.
- How OLK should represent disputed, historical, overlapping, or changing
  jurisdictional scope.

### Legal system

**Category:** Context concept
**Status:** Draft

**Definition**

A set of institutions, recognized sources of law, procedures, interpretive
practices, and legal traditions through which law is created, administered,
interpreted, and enforced.

**Invariants**

- A legal system is not assumed to align one-to-one with a country or
  jurisdiction.
- Multiple legal systems may coexist or interact within a jurisdiction.
- One legal system may operate across multiple jurisdictions.
- Labels such as `civil law`, `common law`, `religious law`, or `mixed system`
  are descriptive classifications and must not substitute for sourced detail.

**Not equivalent to**

- Country
- Jurisdiction
- Legal tradition
- Government
- Court system

**Jurisdiction-specific notes**

Profiles should describe concrete institutions and legal sources before
applying broad legal-family classifications.

**Open questions**

- Whether `LegalSystem` needs a first-class identity in the core model.
- How to represent interaction between multiple systems without forcing a
  single hierarchy.

### Territory

**Category:** Context concept
**Status:** Placeholder

A geographic area relevant to legal authority or applicability. Its relationship
to countries and jurisdictions requires further definition.

## 2. Sources and provenance

### Source

**Category:** Core concept
**Status:** Draft

An authority, publisher, service, repository, or dataset from which OLK obtains
legal information. A source is not automatically authoritative for every field
it supplies.

### Source document

**Category:** Core concept
**Status:** Draft

Material retrieved from a source in its original representation, together with
the metadata required to verify its origin and integrity.

### Provenance

**Category:** Core concept
**Status:** Draft

The information needed to trace a record or assertion back to its source,
including origin, retrieval details, transformations, and integrity evidence.

### Retrieval

**Category:** Core process
**Status:** Placeholder

The act of obtaining source material at a recorded time through a documented
method.

### Transformation

**Category:** Core process
**Status:** Placeholder

A recorded operation that derives a new representation or assertion from source
or normalized material without replacing the original.

## 3. Legal materials

### Legal material

**Category:** Candidate core concept
**Status:** Placeholder

A broad candidate term for material with legal relevance collected or described
by OLK. Its boundary is not yet defined.

### Legal instrument

**Category:** Candidate core concept
**Status:** Placeholder

A candidate term for a formally issued legal or normative instrument. Its
cross-jurisdiction scope requires research.

### Legal document

**Category:** Candidate core concept
**Status:** Draft

A normalized OLK identity for a legal instrument, decision, guidance document,
or other legal material. It is distinct from both its source representation and
its individual versions.

### Legal document version

**Category:** Candidate core concept
**Status:** Draft

A particular version or temporal state of a legal document.

### Provision

**Category:** Candidate core concept
**Status:** Draft

An addressable structural unit within legal material, such as an article,
section, paragraph, or item. The hierarchy, labels, and legal significance of
these units may be jurisdiction- or document-specific.

## 4. Time and applicability

### Enactment

**Category:** Candidate core concept
**Status:** Placeholder

A legally significant act through which an instrument is made or adopted. This
term must not be assumed to have one procedure across jurisdictions.

### Promulgation

**Category:** Candidate core concept
**Status:** Placeholder

A formal act or process by which an instrument is officially proclaimed. It may
not exist as a distinct event in every jurisdiction.

### Publication

**Category:** Candidate core concept
**Status:** Placeholder

The release of material through an official or other documented publication
channel. Publication does not necessarily make a rule effective.

### Commencement

**Category:** Candidate core concept
**Status:** Placeholder

The event or condition through which all or part of an instrument begins to
operate. Jurisdiction profiles must describe the applicable legal meaning.

### Effective period

**Category:** Candidate core concept
**Status:** Draft

The period during which a legal rule or version has legal effect. It must not be
confused with enactment, promulgation, publication, source-update, retrieval, or
query dates.

### Applicability

**Category:** Candidate core concept
**Status:** Placeholder

The conditions under which legal material applies to a place, person, subject,
event, or period. Applicability is not assumed to be identical to effectiveness.

### As-of date

**Category:** Query concept
**Status:** Placeholder

The reference date or time for a query or assessment. It is not an intrinsic
date of the underlying legal material.

## 5. Adjudication

### Court

**Category:** Candidate core concept
**Status:** Placeholder

An institution authorized to decide certain legal matters. Court hierarchy and
competence are jurisdiction-specific.

### Tribunal

**Category:** Candidate core concept
**Status:** Placeholder

An adjudicative body whose classification and relationship to courts depend on
the relevant jurisdiction.

### Case

**Category:** Candidate core concept
**Status:** Draft

A matter handled by a court, tribunal, or other adjudicative body. A case may
produce multiple decisions and is not automatically a precedent.

### Proceeding

**Category:** Candidate core concept
**Status:** Placeholder

A procedural course or stage through which a legal matter is handled. Its
relationship to a case requires further definition.

### Decision

**Category:** Candidate core concept
**Status:** Draft

A judgment, order, opinion, or other determination made within a case or
proceeding.

### Precedent

**Category:** Derived or assessed concept
**Status:** Draft

A legal characterization of the authority or relevance of a decision within a
particular legal context. OLK models this separately from the existence of the
case or decision.

### Authority

**Category:** Derived or assessed concept
**Status:** Placeholder

The legally relevant weight, status, or effect attributed to a source,
instrument, decision, or assertion in a documented context.

## 6. Relationships

### Citation

**Category:** Candidate core relationship
**Status:** Placeholder

A reference from one identifiable legal or analytical object to another. A
citation does not by itself establish approval, authority, or binding effect.

### Amendment

**Category:** Candidate core relationship
**Status:** Placeholder

A sourced relationship in which one legal act or event changes another legal
object.

### Repeal

**Category:** Candidate core relationship
**Status:** Placeholder

A sourced legal relationship or event that removes legal effect from all or
part of an object. Its precise operation is jurisdiction-specific.

### Supersession

**Category:** Candidate core relationship
**Status:** Placeholder

A relationship in which one object replaces another for a documented purpose or
scope. Supersession must not be inferred solely from chronology.

### Derivation

**Category:** Provenance relationship
**Status:** Placeholder

A relationship recording that one representation or assertion was produced
from another through a documented transformation.

## Current terminology priorities

The next review should address:

1. Whether `Country` and `Legal system` belong in the core model or contextual
   metadata.
2. Whether `Jurisdiction` requires typed dimensions.
3. Whether `Legal material`, `Legal instrument`, and `Legal document` are three
   distinct concepts.
4. Whether `Provision` is sufficiently neutral across legislative, judicial,
   and administrative material.
5. How to name source assertions, normalized assertions, and derived assertions.
