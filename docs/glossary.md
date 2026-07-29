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

A political and geographic entity treated as a country by an identified source
or jurisdiction profile for a documented purpose. OLK does not determine
country status through one universal legal test.

**Invariants**

- A country is not the default unit of legal applicability.
- One country may contain multiple jurisdictions or legal systems.
- A legal framework may extend beyond or operate across country boundaries.
- Country identifiers must not replace jurisdiction identifiers.
- A country does not determine legal applicability or territorial extent.
- `Country` is contextual metadata, not a first-class legal-domain identity in
  the neutral core.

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

### Jurisdiction

**Category:** Context reference
**Status:** Draft

**Definition**

A named legal context used to organize and interpret legal materials,
institutions, authority assertions, and jurisdiction-specific rules.

**Invariants**

- A jurisdiction is identified independently from a country.
- Jurisdictions may overlap, contain other jurisdictions, or participate in
  supranational or shared legal frameworks.
- A source may publish material for multiple jurisdictions.
- A jurisdiction does not by itself determine territorial, personal,
  institutional, or subject-matter applicability.
- A jurisdiction does not by itself determine a country, territory, court
  hierarchy, language, citation system, legal system, or body of law.
- Jurisdictional scope must be sourced rather than inferred from a publisher's
  location.
- The neutral core may carry an opaque, extensible `JurisdictionRef`, but the
  referenced legal meaning belongs in a jurisdiction profile.

**Not equivalent to**

- Country
- Territory
- Legal system
- Government
- Source
- Court

**Jurisdiction-specific notes**

Profiles should explain how a jurisdiction is constituted, its relationship to
countries, territories, legal systems, and other jurisdictions, and which
dimensions of authority the profile covers. Relationships must be
provenance-backed and time-scoped when they can change.

**Open questions**

- Which identifier namespaces and profile-resolution mechanism should be used
  by `JurisdictionRef`.
- Which explicit extension concepts are needed for adjudicative competence and
  institutional authority.

### Legal system

**Category:** Context concept
**Status:** Draft

**Definition**

A set of institutions, recognized sources of law, procedures, interpretive
practices, and legal traditions through which law is created, administered,
interpreted, and enforced for a stated scope and time.

**Invariants**

- A legal system is not assumed to align one-to-one with a country or
  jurisdiction.
- Multiple legal systems may coexist or interact within a jurisdiction.
- One legal system may operate across multiple jurisdictions.
- Labels such as `civil law`, `common law`, `religious law`, or `mixed system`
  are descriptive classifications and must not substitute for sourced detail.
- `LegalSystem` is not a first-class legal-domain identity in the neutral core.
- Legal-system classifications must identify their provenance, scope, time,
  classifier, and uncertainty.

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

- How to represent interaction between multiple systems without forcing a
  single hierarchy.

### Territory

**Category:** Context concept
**Status:** Draft

**Definition**

A geographic area referenced by an assertion about legal authority or
applicability.

**Invariants**

- A territory does not by itself assert sovereignty, ownership, country status,
  jurisdiction, or legal effect.
- Territorial identity, names, boundaries, and external identifiers may be
  time-dependent, overlapping, disputed, or uncertain.
- Territorial applicability is represented through a sourced
  `ApplicabilityRule`, `EffectPeriod`, or query scope rather than inferred from
  a country or jurisdiction.
- The neutral core may carry an opaque spatial-scope reference. Concrete
  territory records and boundary representations belong in profiles or
  referenced geographic datasets.

**Not equivalent to**

- Country
- Jurisdiction
- Administrative subdivision
- Applicability
- Sovereignty

**Jurisdiction-specific notes**

Profiles should document how territorial references relate to local
administrative units, legal authority, and applicability. Relationships must
retain their temporal scope, provenance, and disputed or uncertain status.

**Open questions**

- Which spatial identifier and geometry standards, if any, OLK should support.
- How spatial-scope references should represent historical or indeterminate
  boundaries without claiming false precision.

The boundary among these four concepts is established by
[ADR 0006](adr/0006-separate-legal-context-from-geographic-and-applicability-scope.md).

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

**Category:** Core concept
**Status:** Draft

**Definition**

A stable OLK identity for primary or quasi-primary material produced by a
public authority or through a legal process. A legal material can have multiple
versions, representations, languages, classifications, and source documents.

**Invariants**

- Legal identity is distinct from source representation and retrieved bytes.
- Legal material does not imply binding legal authority.
- One legal material may have multiple versions and source documents.
- One source document may contain or evidence multiple legal materials.
- Classification as an instrument, decision, guidance, or another legal role is
  distinct from identity.
- During the initial scope, scholarship, commentary, journalism, and general
  explanatory works are excluded.

**Not equivalent to**

- Legal instrument
- Legal material version
- Source document
- Publication file
- Secondary material

**Jurisdiction-specific notes**

Jurisdiction profiles define which public authorities, legal processes, and
material kinds are recognized. A jurisdiction-specific label must not be
treated as an exact mapping without evidence.

**Open questions**

- How to identify material assembled from several legally distinct acts.
- How to represent a material whose identity is disputed or changes between
  sources.

### Legal material version

**Category:** Core concept
**Status:** Active

**Definition**

An officially recognizable content state of the same legal material. A version
records substantive content identity and is independent from language,
serialization format, retrieval event, and legal effectiveness.

**A new version is created when**

- An amendment changes the content of the affected legal material.
- An official correction or corrigendum establishes corrected content.
- A court or tribunal issues a corrected, amended, revised, or superseding form
  of the same decision or order.
- Administrative guidance or similar material is formally revised while
  retaining the same legal-material identity.
- An authoritative republication establishes a distinct official content state
  of the same material.

An amending, correcting, or repealing instrument is itself a separate
`LegalMaterial`. Its legal effect may also produce a new version of the material
that it changes.

**A new version is not created solely because**

- XML, HTML, PDF, or another serialization is added or changed.
- The same content is retrieved again.
- A website layout, URL, or non-substantive source metadata changes.
- The content appears in another language.
- An already-defined commencement date arrives.
- Effectiveness, applicability, or expiration changes without a content change.

**Invariants**

- A version belongs to exactly one stable `LegalMaterial` identity.
- Version identity is distinct from source-document identity.
- Multiple source documents may evidence one version.
- One source document may evidence or contain multiple versions or materials.
- Chronological sequence alone does not prove that two records are different
  versions.
- A new version requires provenance for the event or authority that established
  the distinct content state.

**Not equivalent to**

- Legal material
- Source document
- Retrieval
- Serialization
- Language expression
- Consolidated representation
- Effective period
- Legal status

**Jurisdiction-specific notes**

Jurisdiction profiles determine which acts, corrections, republications, or
procedures officially establish a distinct content state. OLK must not infer
that a publisher update has legal effect.

**Open questions**

- How to represent simultaneous authoritative language expressions.
- How to identify competing official versions when sources disagree.
- Whether metadata corrections can establish a new version when the corrected
  metadata is legally significant.

See [ADR 0002](adr/0002-define-legal-material-version-semantics.md).

### Language expression

**Category:** Core concept
**Status:** Active

An immutable linguistic realization of one `LegalMaterialVersion` in one or
more identified languages.

A language expression:

- Is distinct from the material version and from source documents.
- May be evidenced by XML, HTML, PDF, or other source documents.
- Does not assume that one original or primary language exists.
- May be one of several equally authoritative expressions.
- Preserves source-native language labels in addition to normalized language
  identifiers.
- Does not become authoritative merely because a public body publishes it.

A revision to a non-authentic translation creates a new language expression
linked through `supersedes`; it does not create a new material version. An
official correction to authentic text may establish a new
`LegalMaterialVersion` when it changes the legally recognized content state.

### Language expression authority

**Category:** Sourced assertion
**Status:** Active

A provenance-backed assertion describing the legal status of a language
expression for a jurisdiction and scope.

Possible classifications include `authentic`, `equally-authentic`,
`official-non-authentic`, `authorized-translation`,
`unofficial-translation`, `unknown`, and `disputed`. These labels are
extensible and are not a closed universal enumeration.

Authority is independent from production method. A human or machine translation
may still be unofficial, and parallel authentic texts need not have one
translation source.

### Expression alignment

**Category:** Derived relationship
**Status:** Draft

A mapping between identifiable portions of two language expressions.
Alignments may be one-to-one, one-to-many, many-to-one, or absent.

Every alignment records its method, provenance, and uncertainty. Machine- or
AI-derived alignment is not treated as an official correspondence without
separate evidence.

See [ADR 0004](adr/0004-separate-language-expressions-from-content-versions.md).

### Consolidation

**Category:** Derived transformation
**Status:** Active

A provenance-backed transformation that combines an identified base expression
with sourced changes for a defined legal time, knowledge cutoff, applicability
scope, and policy.

A consolidation records:

- Its subject and base expression.
- Applied, pending, unapplied, and conflicting changes.
- `as_of` and `known_as_of`.
- Applicability scope and consolidation policy.
- Producer, method, tool version, and complete provenance.

Consolidation does not by itself establish a new `LegalMaterialVersion`.
Jurisdiction profiles and source adapters define the legal and editorial rules
used by a `ConsolidationPolicy`.

### Consolidated expression

**Category:** Derived representation
**Status:** Active

An immutable linguistic and structured output of one consolidation.

A consolidated expression records its language, content hash, completeness,
warnings, authority assertions, and supporting source documents. It remains
traceable to the base expression and every applied or unresolved change.
Official publication does not by itself make the expression authentic or
legally effective.

Source-provided and OLK-generated consolidated expressions use the same model,
but retain distinct producer, method, and authority assertions. AI-generated
content must remain identified as derived and must not silently resolve missing
or ambiguous changes.

See [ADR 0005](adr/0005-model-consolidation-as-a-derived-expression.md).

### Legal instrument

**Category:** Candidate core concept
**Status:** Draft

**Definition**

A legal role or classification for material formally made, issued, adopted,
concluded, or recognized through legal authority or process and intended to
create, modify, repeal, record, or otherwise carry legal effect.

**Invariants**

- Not every legal material is a legal instrument.
- Instrument classification does not determine binding effect by itself.
- Instrument kinds are extensible and may be jurisdiction-specific.
- Labels such as `Act`, `Regulation`, `Decree`, `Order`, or `Treaty` must not be
  fixed as a universal closed core enumeration.

**Not equivalent to**

- Legal material
- Decision
- Administrative guidance
- Source document
- Publication

**Jurisdiction-specific notes**

Jurisdiction profiles define instrument kinds, issuing authority, legal effect,
and relationships to other materials.

**Open questions**

- Whether `LegalInstrument` should be a role, a type with shared invariants, or
  both.
- How to classify material that combines normative, administrative, and
  adjudicative functions.

### Legal document

**Category:** Discouraged term
**Status:** Active

Do not use `LegalDocument` as a core model concept. It is ambiguous between a
stable legal identity, a version, a human-readable representation, and a
retrieved source artifact.

Use a more precise term:

- `LegalMaterial` for stable legal identity.
- `LegalMaterialVersion` for an identified state of that material.
- `SourceDocument` for material retrieved from a source.
- `LegalInstrument`, `Decision`, or `Guidance` for a legal role or
  classification.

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

### Legal effect event

**Category:** Core concept
**Status:** Active

A sourced event or legally recognized condition that establishes or changes an
effect associated with a legal material, material version, provision version,
or other addressable subject.

Event types may include commencement, suspension, resumption, repeal,
expiration, annulment, or revival. The list is extensible because the meaning
and legal operation of each event are jurisdiction-specific.

An event records its subject, type, occurrence time, legal-effect time, scope,
basis, and provenance. Its occurrence time and legal-effect time must remain
distinct.

### Effect period

**Category:** Core concept
**Status:** Active

A half-open interval `[from, until)` during which a specified legal effect is
asserted for a particular subject and scope.

An effect period:

- May apply to a `LegalMaterialVersion`, `ProvisionVersion`, or another
  addressable subject.
- Identifies the kind of effect; it is not an unqualified date range.
- Records scope and provenance.
- Does not imply universal applicability.
- May have an unknown or open end.

Do not attach one universal effect period to a material when its provisions
commence, expire, or are suspended at different times.

### Effective period

**Category:** Discouraged term
**Status:** Active

Avoid an unqualified `EffectivePeriod` core concept because it can conflate the
effect type, subject, scope, and applicability. Use `EffectPeriod` with an
explicit effect and scope.

### Applicability

**Category:** Candidate core concept
**Status:** Draft

The conditions under which legal material applies to a place, person, subject,
event, or period. Applicability is not assumed to be identical to effectiveness.

### Applicability rule

**Category:** Core concept
**Status:** Draft

A sourced rule describing the temporal, territorial, personal,
subject-matter, or conditional scope in which a legal material or provision
applies.

Applicability rules are independent from content versions and effect periods.
Initially, OLK may combine structured scope fields with preserved source text
rather than claiming every condition is machine-executable.

### Legal state

**Category:** Derived concept
**Status:** Active

A context-dependent assessment of legal effect and applicability. Do not store
one mutable `LegalState` value as authoritative source data.

Legal state is derived for a subject, legal-time reference, knowledge-time
reference, and scope from sourced events, effect periods, applicability rules,
and provenance.

### Legal state snapshot

**Category:** Query result
**Status:** Active

A derived, point-in-time summary of legal state for a specified subject and
scope. It includes its query parameters, supporting events and periods,
provenance, and any uncertainty or dispute.

Possible summary labels include `not_yet_effective`, `in_effect`,
`partially_in_effect`, `suspended`, `expired`, `repealed`, `unknown`, and
`disputed`. These labels are derived conveniences rather than universal source
facts or a closed jurisdiction-neutral enumeration.

### As-of date

**Category:** Query concept
**Status:** Active

The legal-time reference for a query or assessment: when the asserted legal
effect or applicability is evaluated. It is not an intrinsic date of the
underlying legal material.

### Known-as-of time

**Category:** Query concept
**Status:** Active

The knowledge-time boundary for a query: which information and provenance OLK
is permitted to use when deriving an answer.

`KnownAsOf` must remain distinct from `AsOf` and `RetrievedAt`. A retrospective
effect may have an earlier legal time than the time at which OLK could know
about it.

See [ADR 0003](adr/0003-derive-legal-state-from-sourced-effects.md).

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

1. Which identifier namespaces and resolution mechanisms should be used for
   jurisdiction and spatial-scope references.
2. Which explicit extension concepts are needed for adjudicative competence
   and institutional authority.
3. Whether `LegalInstrument` should be a role, a type, or both.
4. How and when a future `SecondaryMaterial` concept should relate to
   `LegalMaterial`.
5. Whether `Provision` is sufficiently neutral across legislative, judicial,
   and administrative material.
6. Which structured scope fields are safe across jurisdictions and which
   applicability conditions must remain source text.
7. Which language-tag standard and source-label preservation rules OLK should
   adopt.
8. How to name source assertions, normalized assertions, and derived assertions.
