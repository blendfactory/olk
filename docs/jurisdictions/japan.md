---
status: draft
last-reviewed: 2026-07-29
---

# Japan

## Profile metadata

- **Candidate jurisdiction reference:** `olk-jurisdiction:jp`
- **Preferred English label:** Japan
- **Source-language label:** 日本 (`ja`)
- **Temporal scope:** the constitutional order in effect from 1947-05-03,
  with older material included only where a cited source establishes its
  continuing relevance
- **Evidence cutoff (`known_as_of`):** 2026-07-29
- **Maintainer:** Open Legal Knowledge project

The namespace and local identifier above are candidates for profile testing,
not an accepted identifier scheme. They must not be inferred from an ISO
country code, e-Gov law ID, publisher code, or domain name.

## Purpose and boundaries

This profile tests whether OLK can describe Japan as its first reference
jurisdiction without moving Japanese institutions, legal-material kinds,
procedures, identifiers, or applicability rules into the neutral core.

The initial use cases are:

- Preserving and normalizing national legislation retrieved through e-Gov
- Keeping legal-material identity distinct from e-Gov records and law IDs
- Distinguishing enactment, promulgation, commencement, source update,
  retrieval, and point-in-time query semantics
- Representing Japanese and translated language expressions with distinct
  authority
- Identifying which Japanese concepts require profile vocabulary or source
  mappings

This draft does not yet provide:

- A complete account of Japanese law or legal history
- A complete model of local public entities or local enactments
- Territorial, personal, or subject-matter applicability rules for every
  material
- A complete court, precedent, or citation model
- A determination of the legal authority of every publisher or database
- Legal advice or a final interpretation of Japanese law

Profile identity is contextual. It does not imply that every associated
material applies uniformly throughout a single territory or to every person,
institution, subject, or event.

## Identity and references

The profile currently uses this candidate reference:

```text
namespace: olk-jurisdiction
identifier: jp
```

No external identifier is accepted as an exact identity mapping at this stage.
Country codes, geographic identifiers, and source-native law identifiers have
different scopes and require their own namespace, provenance, and mapping
review.

Historical continuity before the Constitution took effect on 1947-05-03 is
outside the verified identity scope of this draft. Older instruments that
remain represented by e-Gov must retain their original kinds and dates without
being treated as evidence that the current profile identity applies
retrospectively without qualification.

## Context relationships

| Subject | Relationship type | Object | Scope | Valid from | Valid until | Provenance | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `olk-jurisdiction:jp` | `associated-country` | Japan | profile context only | unknown | unknown | Constitution and official institutional sources | normalized, draft |
| `olk-jurisdiction:jp` | `has-constitutional-order` | Constitution of Japan | national constitutional institutions | 1947-05-03 | open | Constitution, Article 100 | source-backed |

These relationship types are profile vocabulary. They are not proposed as
closed core enums.

### Countries

Japan is used both as the preferred jurisdiction-profile label and as a
country label in the cited official sources. OLK keeps the two identities
conceptually separate. Their association does not establish the territorial
or personal applicability of a particular legal material.

### Territories and spatial scope

This draft intentionally does not define one territory as the default scope of
all Japanese law. Geographic boundaries, local administrative areas, disputed
areas, extraterritorial application, and special applicability rules require
separate sourced assertions.

The Constitution recognizes local public entities and their ability to enact
regulations within law. That supports modelling local legal contexts and
material separately; it does not support deriving all local applicability from
the national profile.

No geometry or external spatial identifier is selected in this draft.

### Legal systems

This profile does not assign Japan to a closed legal-family classification.
Terms such as civil law or mixed system may be useful comparative descriptions,
but they do not establish concrete institutions, authority, or applicability
and would require a classifier, vocabulary, scope, date, evidence, and
uncertainty.

The profile instead records the following sourced institutional facts:

- The Diet is the state law-making organ under Article 41 of the Constitution.
- Executive power is vested in the Cabinet under Article 65.
- Judicial power is vested in the Supreme Court and inferior courts established
  by law under Article 76.
- Local public entities have constitutionally recognized organization,
  administration, and regulation-making dimensions under Articles 92 to 95.

These facts remain jurisdiction-profile assertions. They do not define
universal core institutions.

## Institutions and authority

### National Diet

The Constitution describes the Diet as consisting of the House of
Representatives and the House of Councillors and as the state's law-making
organ. The Cabinet Legislation Bureau describes Cabinet bills as proceeding
through committee and plenary consideration in both Houses, subject to
constitutional exceptions.

OLK should represent the Diet and each House as institutions. The enactment of
an Act is a sourced event associated with a bill and resulting legal material;
it is not a property inferred solely from an e-Gov material-kind code.

### Cabinet and ministries

The Constitution vests executive power in the Cabinet and authorizes the
Cabinet to enact Cabinet Orders to execute the Constitution and Acts, subject
to the stated constraint on penal provisions. The Cabinet Legislation Bureau
describes the review of Cabinet bills before Cabinet decision and submission to
the Diet.

Ministry responsibility, Cabinet Legislation Bureau examination, Cabinet
decision, and submission to the Diet are distinct events or process records.
They do not all create a `LegalMaterialVersion`.

### Courts

The Constitution vests judicial power in the Supreme Court and inferior courts
established by law. It also identifies the Supreme Court as the court of last
resort with constitutional-review power.

This profile does not infer binding precedent, persuasive weight, review status,
or the authority of a judgment from court identity alone. Those remain scoped,
provenance-backed assertions associated with cases and decisions.

### Local public entities

Articles 92 to 95 of the Constitution recognize local self-government, local
assemblies, administration, and regulation-making within law. A local public
entity must not be represented merely as a territory or child node in a single
jurisdiction tree. Institution, territory, competence, legal context, and
material applicability remain separate dimensions.

## Sources and hierarchy of law

Article 98 describes the Constitution as supreme law and states that contrary
Acts, ordinances, imperial rescripts, or other government acts lack legal force
or validity. It also addresses treaties concluded by Japan and established laws
of nations.

This supports a constitutional-priority assertion for the documented scope. It
does not by itself establish a complete, executable hierarchy covering every
national and local material, conflict rule, delegated instrument, treaty, court
decision, or administrative act.

e-Gov is a source, not the jurisdiction and not the authority for every legal
claim in this profile. Its API, coverage, formats, update behavior, and reuse
conditions belong in a separate source assessment.

Japan uses the source-role evidence chain accepted in
[ADR 0007](../adr/0007-use-source-role-evidence-chains-for-japanese-legislation.md):

- The Official Gazette provides publication evidence.
- e-Gov Laws provides operational structured text and source revisions.
- The National Archives of Japan provides archival original evidence.
- The Japanese Law Index provides legislative-history discovery and links.

These roles are question-specific and do not make the sources equivalent.
Conflicts and missing links must remain visible.

## Legal-material kinds

The following mappings are initial and deliberately conservative:

| Local concept | Source-language term | OLK concept | Mapping relationship | Scope | Evidence | Status |
| --- | --- | --- | --- | --- | --- | --- |
| Constitution | 憲法 | `LegalMaterial` with a jurisdiction-specific role | related | current constitutional text | Constitution; e-Gov classification | draft |
| Act | 法律 | `LegalMaterial` with a jurisdiction-specific role | related | national Acts | Constitution Article 41; Cabinet Legislation Bureau | draft |
| Cabinet Order | 政令 | `LegalMaterial` with a jurisdiction-specific role | related | Cabinet enactments | Constitution Article 73; e-Gov classification | draft |
| Cabinet Office or Ministerial Ordinance | 府省令 | `LegalMaterial` with a jurisdiction-specific role | related | issuing authority and delegation must be sourced | e-Gov classification | draft |
| Rule | 規則 | `LegalMaterial` with a jurisdiction-specific role | related | e-Gov source category; issuer varies | e-Gov classification | draft |
| Imperial Order | 勅令 | `LegalMaterial` with a historical jurisdiction-specific role | related | retained historical material; current effect requires evidence | e-Gov classification | draft |

The e-Gov categories are source-native classifications. e-Gov documents that
some historical instruments are grouped with Acts or Cabinet Orders for its
system. OLK must preserve the original kind and the source mapping instead of
treating the e-Gov category as proof of universal legal equivalence.

An e-Gov law ID is a source-native identifier. It maps to retrieved and
normalized records with provenance but does not replace `LegalMaterial`
identity.

## Legal events and time

For Cabinet bills resulting in Acts, the Cabinet Legislation Bureau describes
a sequence including drafting, examination, Cabinet decision, Diet
consideration, enactment, and promulgation.

The initial event distinctions are:

- `bill-drafted`: process event; does not create enacted legal material
- `bureau-examined`: process assertion concerning a Cabinet bill
- `cabinet-submission-decided`: process event
- `submitted-to-diet`: process event
- `enacted`: legally significant event establishing the Act, subject to the
  applicable constitutional procedure
- `promulgated`: publication-related legal event, recorded separately from
  enactment and commencement
- `commenced`: legal-effect event, potentially applying at material or
  provision level
- `source-updated`: publisher event that does not prove legal change
- `retrieved`: provenance event

The Cabinet Legislation Bureau states that promulgation occurs through
publication in the Official Gazette and that Acts usually specify commencement
in supplementary provisions. OLK must therefore not collapse enactment,
promulgation, and commencement into one date.

Staged commencement, commencement on a later date determined by another
instrument, exceptions, and transitional provisions require provision-level
`LegalEffectEvent`, `EffectPeriod`, or `ApplicabilityRule` records when the
source supports them.

## Applicability

The profile establishes no default rule that national material applies to every
place or person associated with Japan. Applicability may depend on:

- Time, including staged, prospective, or retrospective operation
- A geographic or administrative area
- Nationality, residence, domicile, status, or another personal condition
- Subject matter, transaction, event, proceeding, or institution
- Transitional, savings, exception, or delegation provisions
- Facts and interpretations not safely reducible to a closed expression

Structured fields may record source-stated dates, references, and explicit
scope identifiers. The original Japanese provision and its provenance must
remain available. OLK must preserve text and uncertainty where evaluating the
condition requires external facts or legal interpretation.

## Courts, cases, and authority

The initial institutional structure distinguishes the Supreme Court and
inferior courts established by law. A complete list and time-aware organization
of High, District, Family, and Summary Courts remains future profile work.

Court identity, case identity, decision identity, procedural posture, appeal
history, constitutional review, publication, and assessments of precedent or
authority must remain separate.

Supreme Court publication or inclusion in a judgment database is evidence of a
source representation. It does not by itself establish that a decision is
binding for every court, issue, time, or procedural context.

## Languages and expressions

Japanese source text and normalized language metadata remain separate. The
Japanese Law Translation Database System states that its translations are not
official texts, may not all be final, and are reference materials; it directs
users to original Japanese texts published in the Official Gazette for
interpretation and application.

Accordingly:

- Japanese and English representations are separate `LanguageExpression`
  records.
- A government-provided English translation is not inferred to be authentic.
- Translation status, revision, producer, source, and retrieval time are
  preserved.
- A revised reference translation does not create a
  `LegalMaterialVersion`.
- Quotes retain both the language expression and source document used.

The status of Japanese texts retrieved from e-Gov, as compared with promulgated
Official Gazette text and later amended or consolidated representations,
requires source-specific assessment and provenance. Publication by a government
service alone must not be converted into an unqualified `authentic` assertion.

## Citation practices

Japanese legislation commonly uses a source-visible law number containing an
era year, material kind, and serial number. e-Gov additionally uses a
machine-readable law ID whose structure encodes source-specific distinctions,
including law kind and, for Acts, bill origin.

OLK should preserve:

- The original Japanese law number
- A parsed representation with parser version and source
- The e-Gov law ID as a source-native identifier
- The human-readable title and source-language label
- Historical issuing-authority names as published

No e-Gov ID structure, Japanese era encoding, or Japanese citation grammar
belongs in the neutral core.

Case citation practices remain unresolved and must not be inferred from the
Supreme Court website's search identifiers.

## Required extensions

The profile currently identifies these candidate extensions:

### Japanese legal-material kind vocabulary

Needed to preserve `憲法`, `法律`, `政令`, `勅令`, `府省令`, and `規則`, including
issuing authority and historical distinctions. It maps to extensible
legal-material roles without creating a closed core enum.

### Japanese legislative-process events

Needed to distinguish Cabinet-bill examination, Cabinet decision, Diet
submission, enactment, promulgation, and commencement. Only the shared event
and provenance structure belongs in core; Japanese procedures and labels
remain in the profile.

### e-Gov identifier mapping

Needed to preserve law IDs, law numbers, classifications, and update metadata.
This is principally a source-adapter extension and must link to a source
assessment.

### Japanese applicability vocabulary

May be needed for source-stated commencement formulas, supplementary
provisions, transitional measures, and cross-references. No vocabulary should
be promoted before representative materials are examined.

## Provenance register

All sources below were checked on 2026-07-29.

| Source | Publisher or authority | Supports | Status and reuse notes |
| --- | --- | --- | --- |
| [The Constitution of Japan](https://www.shugiin.go.jp/internet/itdb_english.nsf/%20html/statics/english/constitution_e.htm) | House of Representatives | Institutions, local self-government, constitutional priority, constitutional dates | Official institutional site; English text must not silently replace Japanese source text |
| [The law-making process](https://www.clb.go.jp/english/process/) | Cabinet Legislation Bureau | Cabinet-bill process, enactment, promulgation, commencement | Official explanatory source; specific legal conclusions still require primary legal text |
| [Judicial System in Japan](https://www.courts.go.jp/english/judicial_sys/index.html) | Supreme Court of Japan | Court-system source index | Official institutional source; detailed court structure remains to be extracted and reviewed |
| [e-Gov registered law counts and categories](https://laws.e-gov.go.jp/registdb/) | Digital Agency e-Gov Laws | Source-native law kinds and coverage | Dynamic source page; classifications may include historical normalization |
| [Law kinds and law IDs](https://laws.e-gov.go.jp/docs/law-data-basic/607318a-lawtypes-and-lawid/) | e-Gov Laws documentation | Source-native identifiers, kinds, and numbering | Alpha documentation; site warns that content may change and may not represent an official government view |
| [Japanese Law Translation Database System](https://www.japaneselawtranslation.go.jp/en/laws/) | Ministry of Justice | Translation authority and finality notices | Translations are stated to be non-official reference material |
| [Official Gazette](https://www.kanpo.go.jp/) | Government of Japan; publication by the Prime Minister under the governing Act | Publication and promulgation evidence | Acquisition and reuse require a separate source assessment |
| [National Archives of Japan Digital Archive](https://www.digital.archives.go.jp/fonds/3602556) | National Archives of Japan | Signed originals and archival records | Record-level coverage and reuse require assessment |
| [Japanese Law Index](https://hourei.ndl.go.jp/) | National Diet Library | Amendment history, bills, deliberation history, and source links | Index assertions do not replace underlying source documents |

Source assessments must separately record canonical URLs, retrieval times,
content hashes, parser versions, coverage, API stability, and reuse terms
before acquisition or redistribution.

## Conflicts, uncertainty, and omissions

- The final `JurisdictionRef` namespace and resolution mechanism are undecided.
- No country or spatial identifier mapping has been accepted.
- The constitutional English page is an official institutional publication,
  but this profile does not classify it as an authentic legal expression.
- e-Gov alpha documentation is useful source evidence but explicitly warns
  that it may change and may not state the Government's official view.
- e-Gov classification can normalize historical instruments into modern
  categories; legal status must be supported independently.
- Source roles for the Official Gazette, e-Gov Laws, the National Archives, and
  the Japanese Law Index are established by ADR 0007, but acquisition,
  licensing, record-level coverage, and conflict-resolution procedures remain
  incomplete.
- Local legal contexts, local enactment kinds, and their territorial and
  institutional relationships are incomplete.
- Court hierarchy, case identifiers, appeal relations, and authority
  assessments are incomplete.
- Treaty, customary, administrative, and regulatory materials are not yet
  comprehensively modelled.
- This draft contains normalized engineering interpretations that require
  maintainer review; it does not make final legal determinations.

## Cross-jurisdiction review

The profile structure was checked conceptually against the European Union and
England and Wales examples used by
[ADR 0006](../adr/0006-separate-legal-context-from-geographic-and-applicability-scope.md).
This is a boundary test, not a completed profile or factual assessment of those
jurisdictions.

The following structures transfer without assuming a country-based hierarchy:

- Opaque jurisdiction references
- Provenance-backed, time-scoped context relationships
- Separate country, territory, legal-system, institution, and applicability
  dimensions
- Extensible material kinds and event types
- Separate source-native identifiers
- Sourced language-expression authority

The following Japanese details do not transfer and therefore remain outside
core:

- Diet, Cabinet, and Cabinet Legislation Bureau procedures
- Japanese legal-material kinds and law-number syntax
- e-Gov identifiers and source categories
- Japanese commencement formulas and supplementary-provision practices
- Japanese court names, organization, citation, and authority assessments

## Open questions

1. Which namespace and resolution mechanism should identify the Japan profile?
2. Which source establishes the authoritative Japanese profile label and its
   time scope without conflating country and jurisdiction identity?
3. How should national and local legal contexts relate without using one
   universal containment tree?
4. Which geographic identifiers and boundary sources are suitable for
   territorial applicability, including historical and disputed scope?
5. Which Japanese legal-material kinds need distinct roles, and which e-Gov
   categories are only source representations?
6. What events establish a `LegalMaterialVersion` for Acts, Cabinet Orders,
   ordinances, rules, corrections, and authoritative republications?
7. How should supplementary provisions and staged commencement be represented
   at provision level?
8. What authority classifications apply to Official Gazette, e-Gov, and
   Ministry of Justice language expressions?
9. Which court and case identifiers are stable enough for normalized use?
10. Which source terms and redistribution conditions apply to each dataset?
