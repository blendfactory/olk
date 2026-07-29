---
status: draft
last-reviewed: 2026-07-29
---

# e-Gov Laws API Version 2

## Assessment

**Recommendation:** Adopt with conditions.

e-Gov Laws API Version 2 is suitable as OLK's first source for structured
Japanese national legislation because it exposes source identifiers, revision
metadata, point-in-time retrieval, XML, attachments, and bulk update packages.

Adoption is conditional on OLK:

- Treating e-Gov data as an official government source representation, not as
  the promulgated Official Gazette bytes or an unqualified authentic text
- Preserving every retrieved response and attachment with request and
  provenance metadata
- Keeping e-Gov law and revision identifiers in a source namespace
- Modelling e-Gov revisions separately from OLK legal-material versions and
  legal state
- Retaining attribution and transformation notices required by the applicable
  e-Gov terms and Public Data License 1.0
- Separately reviewing third-party rights and special terms for attachments or
  other exceptional content before redistribution
- Implementing conservative request pacing and contacting the service operator
  before production-scale API harvesting because no numeric rate limit was
  found in the reviewed primary documentation
- Using an initial bulk snapshot, daily update capture, and periodic
  reconciliation because update packages are available for only a limited
  recent window
- Operating e-Gov within the question-specific source-role evidence chain
  established by
  [ADR 0007](../adr/0007-use-source-role-evidence-chains-for-japanese-legislation.md)

This assessment authorizes design work, fixtures from clearly covered content,
and a controlled technical proof of concept. It does not yet recommend
unattended production collection or public redistribution of all attachments.

## Assessment scope

This assessment covers:

- e-Gov Laws API Version 2
- XML bulk downloads exposed by e-Gov Laws
- API and bulk representations of law text, revision metadata, and attachments
- e-Gov's general content terms as they apply to the reviewed site

It does not cover:

- Official Gazette acquisition or redistribution
- The Japanese Law Translation Database System
- National Diet bill data or the National Diet Library's Japanese Law Index
- Court decisions
- Local-government ordinances
- Legal interpretation of a material's applicability or current force
- A final repository or generated-dataset licensing policy

## Publisher and responsibility

- **Service:** e-Gov Laws (`e-Gov法令検索`)
- **Publisher and service operator:** Digital Agency, Government of Japan
- **Jurisdictional context:** Japan
- **API version reviewed:** Version 2, documentation version `2.1.139`
- **Assessment date:** 2026-07-29

The service is an official government publication and retrieval system. It is
not the jurisdiction itself. The authority of each legal text, revision,
metadata field, attachment, or derived consolidation must be assessed
separately.

## Source status and authority

### Sourced facts

e-Gov Laws provides search and retrieval for categories including the
Constitution, Acts, Cabinet Orders, Imperial Orders, Cabinet Office and
Ministerial Ordinances, and Rules. The service exposes registered-law counts,
source-native categories, XML downloads, APIs, and a standard XML schema.

The API documentation states that API Version 2 uses data published by e-Gov
Laws. It provides revision-aware law metadata and text retrieval.

The e-Gov law-data documentation describes revisions as texts produced by
applying amendment provisions to the amended law. e-Gov pages also warn that
some historical information is not published and direct users to the Japanese
Law Index for omitted history.

The law-data documentation is explicitly an alpha publication. It states that
it may change, may be simplified, and, unless otherwise noted, may not represent
an official Government view.

### OLK assessment

The service is an official source for the bytes and metadata that it publishes.
That does not establish that:

- The retrieved XML is the original promulgated artifact
- Every revision history is complete back to enactment
- A retrieved point-in-time text resolves every legal-effect or applicability
  question
- Source status values are universal legal facts
- Every representation or attachment has identical authority or reuse terms

OLK should use `official-source` or a similarly scoped source assertion for
e-Gov publication. It should not infer `authentic`, `complete-history`,
`currently-applicable`, or `official-consolidation` without separate evidence.

## Coverage and known omissions

### Sourced facts

e-Gov publishes registered material in source-native categories and reports
current, repealed, expired, or otherwise processed records. The exact contents
and counts are dynamic.

The service includes historical kinds such as Imperial Orders. Its
classification page states that some historical instruments are categorized
as Acts or Cabinet Orders within the system.

Individual law pages can state that unlisted historical information is
available through the Japanese Law Index. The revision documentation explains
that data preparation may begin with a baseline revision rather than the
original promulgated revision.

### Consequences

- Coverage must be measured from each retrieved snapshot, not copied as a
  timeless count into OLK.
- The first revision returned by the API does not prove that it is the first
  legal or published version.
- Historical source kinds must be preserved separately from e-Gov's normalized
  category.
- Missing revisions, attachments, local materials, bills, treaties, notices,
  administrative guidance, and other materials must remain explicit.
- OLK needs other sources for publication evidence, omitted history, and
  material outside e-Gov coverage.

## Access methods

### API Version 2

The reviewed OpenAPI documentation exposes these public HTTP `GET` endpoints
and does not document an API key or another authentication scheme:

| Endpoint | Purpose |
| --- | --- |
| `/api/2/laws` | Search and list laws with identity and revision metadata |
| `/api/2/law_revisions/{law_id_or_num}` | List revisions for one law |
| `/api/2/law_data/{law_id_or_num_or_revision_id}` | Retrieve structured law text and metadata |
| `/api/2/attachment/{law_revision_id}` | Retrieve one attachment or a ZIP of attachments |
| `/api/2/keyword` | Search law text |
| `/api/2/law_file/{file_type}/{law_id_or_num_or_revision_id}` | Download XML, JSON, HTML, RTF, or DOCX |

The API supports JSON and XML response envelopes for several endpoints. The
law-file endpoint exposes `xml`, `json`, `html`, `rtf`, and `docx`.
Attachments documented by the API include JPEG and PDF files.

The API documentation marks the following as trial functionality that may
change:

- JSON returned by the law-text endpoint
- JSON returned by the law-file endpoint
- Certain keyword-search responses involving a parameter named `law_num`

### Bulk download

e-Gov exposes:

- A complete XML-only law-data package
- Category-specific packages
- Recently updated law-data packages by update date

The bulk page states that a package containing all images and forms is too
large for a single all-data download and directs users to category packages or
the API. The API documentation states that recent update packages are
available for the past three months.

### Recommended access pattern

1. Acquire a dated XML-only full snapshot.
2. Preserve the downloaded archive without rewriting it.
3. Record every member name, byte length, and content hash.
4. Retrieve required attachments separately and record their relation to a
   revision.
5. Capture update packages at least daily.
6. Periodically acquire another full snapshot and reconcile it against the
   locally derived state.
7. Use the API for targeted history, metadata, and attachment retrieval rather
   than rebuilding the initial corpus through thousands of individual calls.

This pattern is a recommendation, not a fact stated by e-Gov.

## Identifiers and canonical requests

### Law ID

e-Gov documents `law_id` as a machine-readable identifier designed to
correspond one-to-one with a law number. Its encoded components include era,
source-native law kind, issuing-authority distinctions for some kinds, and a
serial number.

OLK should store it as:

```text
namespace: jp-egov-law-id
value: <law_id>
```

It must not become the universal `LegalMaterial` identifier because:

- Its structure is Japan- and e-Gov-specific.
- It encodes source classifications.
- Historical issuer names and categories require preservation.
- A law number can identify a legal publication convention without resolving
  every OLK identity question.

### Law revision ID

The documented structure is:

```text
[law_id]_YYYYMMDD_[amending_law_id]
```

The date represents the enforcement date of the relevant amendment provision.
For an initial or baseline revision, the final component can be zeroes.
Staged commencement can result in several revisions.

OLK should store the complete value in a source namespace:

```text
namespace: jp-egov-law-revision-id
value: <law_revision_id>
```

A revision ID is a strong source identifier for retrieving one e-Gov revision.
It is not automatically an OLK `LegalMaterialVersion` because:

- e-Gov revisions are effective-date-oriented incorporated texts.
- A baseline may start at a data-preparation date rather than promulgation.
- Staged amendment application can produce multiple revisions.
- Source correction or editorial changes may alter bytes or metadata without a
  distinct legal content state.
- Legal effect and applicability cannot be inferred from revision identity
  alone.

### URLs

OLK must preserve:

- The exact request URL
- Endpoint and API version
- Path identifier and query parameters
- Response content type
- Retrieval time
- Redirect target, if any

URLs are retrieval locators, not stable legal identity. API versioning and site
changes can move or alter them.

## Formats and source bytes

### Preferred acquisition format

XML is the preferred normalization input because:

- It is available through API and bulk download.
- e-Gov publishes a law XML schema.
- JSON law-text and file outputs are explicitly marked trial.
- XML retains structure and attributes that simplified JSON can omit.

HTML, RTF, DOCX, and simplified JSON are alternative source representations,
not canonical OLK normalized content. They may be retained when needed for
comparison, accessibility, or evidence.

### Meaning of “original”

OLK should use “original source bytes” to mean the unmodified bytes received
from e-Gov for a particular request. It must not label those bytes as the
original promulgated legal artifact.

The Official Gazette publication, e-Gov structured text, e-Gov incorporated
revision, and an OLK-derived normalized representation are distinct evidence
objects.

## Revision and point-in-time support

### API capabilities

The API provides:

- Revision lists ordered with newer revision IDs first
- Retrieval by exact revision ID
- An `asof` parameter that selects the latest revision at or before a date
- Revision metadata including amendment law, amendment promulgation date,
  amendment enforcement date, scheduled enforcement information, update time,
  repeal-related fields, and current-revision status
- Both an as-of `revision_info` and current `current_revision_info` on law-list
  queries

### Limitations

`asof` is not equivalent to OLK's complete point-in-time legal-state query:

- It selects among revisions available in e-Gov.
- It does not express OLK's `known_as_of` knowledge boundary.
- Revision history can be incomplete.
- Applicability may depend on territory, person, subject matter, event,
  transition, exception, or external fact.
- Provisions that remain in force after repeal or are subject to special
  transitional treatment need separate representation.
- A source status or date can reflect data processing rather than the legal
  event it appears to describe. The API specifically warns that `repeal_date`
  for some `Expire` and `LossOfEffectiveness` records is the data-removal
  processing date, not the actual legal repeal date.

Therefore, API responses are inputs to `LegalEffectEvent`, `EffectPeriod`, and
`ApplicabilityRule` modelling, not authoritative `LegalStateSnapshot` results.

## Update detection

### Available signals

- `revision_info.updated` timestamps
- Revision-list filters including `updated_from` and `updated_to`
- Dated recently updated law-data packages
- The current full XML snapshot
- e-Gov news for API changes and maintenance

### Recommended algorithm

OLK should:

1. Store a retrieval cursor in Japan time for operational convenience while
   preserving timezone-aware timestamps.
2. Re-query an overlap window rather than assuming update timestamps are
   immutable or strictly increasing.
3. Download and hash every changed revision and attachment.
4. Record tombstones or status changes without deleting earlier evidence.
5. Compare identifiers, metadata, and hashes separately.
6. Treat a changed hash as a candidate source change, not proof of a new legal
   version.
7. Run periodic full-snapshot reconciliation because recent bulk updates have a
   three-month availability window and may not expose every correction or
   operational anomaly indefinitely.
8. Preserve the API or bulk package from which each detected change came.

## Authentication, limits, and reliability

### Confirmed

- The reviewed Version 2 endpoints are documented as public `GET` endpoints.
- The reviewed OpenAPI documentation does not describe an API key workflow.
- Responses document client and server error classes.
- e-Gov terms permit temporary suspension and state that material service
  changes or retirement may occur after notice, with emergency interruption
  also possible.
- Large law texts may fail in Swagger UI, and the documentation recommends
  direct endpoint access in that situation.

### Not confirmed

No official numeric request-per-second, request-per-day, concurrency, payload,
or fair-use limit was found in the reviewed Version 2 specification, e-Gov
terms, news, or law-data documentation.

Absence of a published limit is not permission for unlimited traffic.

### Required operational conditions

- Prefer bulk downloads for baseline and routine updates.
- Implement bounded concurrency, exponential backoff, jitter, retry limits, and
  response-size limits.
- Respect `Retry-After` or future rate-limit headers if returned.
- Identify the client responsibly if e-Gov publishes a mechanism for doing so.
- Contact the e-Gov Laws operator before sustained production-scale access and
  record any guidance as assessment evidence.
- Monitor the news page and version the adapter against the retrieved OpenAPI
  specification.

## Terms, retention, and redistribution

### Sourced terms

The e-Gov general terms state that content on `e-gov.go.jp` and its subdomains
is governed by Public Data License 1.0 unless a specific exception or separate
rule is identified.

PDL1.0 permits copying, public transmission, translation, adaptation, and
commercial use subject to its conditions. It requires source attribution.
Edited or processed content must identify the modification and its producer
and must not be presented as unmodified government-produced content.

PDL1.0 also states that:

- Third-party rights remain the user's responsibility.
- Content obtained through external database or API integration follows the
  originating provider's terms.
- Individual laws can impose separate restrictions.
- Excluded or separately licensed content is not covered.
- Content can change, move, or be deleted without notice.
- PDL1.0 is compatible with CC BY 4.0 for covered content.

The e-Gov-specific terms provide attribution examples and repeat the
requirement to disclose editing or processing.

### Assessment

For e-Gov-owned API documentation, metadata, and covered law-data
representations, the reviewed terms support retention, transformation, and
redistribution with attribution and transformation disclosure.

This conclusion is conditional rather than universal:

- OLK has not verified the rights status of every attachment.
- Logos and excluded content are outside the general license.
- Third-party material can require separate permission.
- The terms do not make e-Gov data legally authoritative or complete.
- Public-domain or uncopyrightable status of particular legal texts is not
  needed for this assessment and must not be assumed as the sole reuse basis.

Before publishing a generated dataset, OLK should attach machine-readable
source and transformation notices and complete a sample-based review of
attachments and any source-specific rights labels.

## Required preservation

For each HTTP response or bulk package, OLK must preserve:

- Source identity: e-Gov Laws API Version 2 or e-Gov bulk download
- Exact request URL and method
- API and retrieved OpenAPI specification version
- Retrieval start and completion time
- HTTP status, response headers, content type, and content encoding
- Unmodified response or archive bytes
- Cryptographic content hash and byte length
- Archive member paths, hashes, and lengths
- `law_id`, `law_revision_id`, and law number as source-native values
- Source `updated` timestamp and all promulgation, enforcement, scheduled,
  repeal, and processing-related fields without collapsing their semantics
- Query `asof`, filters, pagination parameters, and update-package date
- Attachment paths, media types, hashes, and revision relationships
- Parser, schema, and adapter versions
- Transformation description, output hash, and warnings
- Applicable terms URL, terms version or retrieval date, attribution text, and
  any exceptional rights notice
- Jurisdiction profile reference

Original bytes must remain immutable. Parser fixes or normalized corrections
produce new derived records and must not rewrite source evidence.

## Adapter-boundary implications

The e-Gov adapter should own:

- API routes and parameter names
- Law and revision ID parsing
- Era and law-kind codes
- e-Gov XML and JSON structures
- Pagination and update-package handling
- Attachment retrieval
- e-Gov status, mission, amendment, and repeal values
- Attribution and source-specific reuse metadata

The neutral core should receive:

- Opaque source and source-record identifiers
- Immutable source documents and hashes
- Provenance events
- Candidate legal-material and version mappings
- Sourced dates with explicit semantics
- Extensible legal-event, applicability, and authority assertions
- Uncertainty and completeness indicators

The adapter must not convert:

- `law_id` directly into universal legal-material identity
- `law_revision_id` directly into a legal-material version
- `asof` output into a complete legal-state snapshot
- `updated` into a legal-effect date
- e-Gov status values into closed core enums
- Government publication into automatic authenticity

## Risks and unresolved questions

### Legal and policy

1. Do all XML, HTML, RTF, DOCX, image, and PDF payloads inherit the same e-Gov
   terms, or do any carry third-party or special notices?
2. What attribution wording should OLK place at dataset, record, and user
   interface levels?
3. Does the operator recommend additional notice for bulk republication or
   long-term mirrors?
4. Which terms version should govern previously acquired snapshots when the
   current terms change?

### Authority and completeness

5. Which e-Gov representations, if any, are officially characterized as
   authentic, official editorial, or reference-only?
6. How should OLK link an e-Gov revision to Official Gazette evidence?
7. How much revision history is missing by material, era, or kind?
8. How are source corrections and retrospective data repairs represented?
9. Which status dates are legal dates and which are data-processing dates?

### Engineering

10. What production rate, concurrency, and payload limits does the operator
    expect?
11. Are ETag, Last-Modified, checksum manifests, or other conditional-retrieval
    mechanisms available in actual responses?
12. Can full and update archives be reproduced or re-downloaded after the
    three-month recent-update window?
13. How stable are law-file XML, HTML, RTF, and DOCX serializations across
    revisions and service releases?
14. How should duplicate category membership and archive overlap be
    deduplicated without discarding evidence?
15. What consistency lag can occur between API, bulk download, and website
    views?

## Required follow-up before production

1. Retrieve and archive the current OpenAPI specification.
2. Run a bounded proof of concept against representative materials:
   - One Act with several historical revisions
   - One staged commencement
   - One repeal or loss-of-effectiveness case
   - One retained prior provision
   - One Imperial Order
   - One Ministerial Ordinance with attachments
3. Compare API XML, law-file XML, bulk XML, website rendering, and available
   Official Gazette evidence.
4. Inspect actual response headers, pagination behavior, size limits, update
   timing, and error handling.
5. Ask the e-Gov Laws operator about production access expectations, rate
   limits, bulk mirroring, archive retention, and attachment rights.
6. Write a machine-readable attribution and transformation policy.
7. Review the assessment after the proof of concept and before enabling
   unattended acquisition or public dataset redistribution.

## Material sources

All sources were checked on 2026-07-29.

- [e-Gov Laws API Version 2 OpenAPI
  documentation](https://laws.e-gov.go.jp/api/2/redoc/)
- [e-Gov Laws API Version 2 Swagger
  UI](https://laws.e-gov.go.jp/api/2/swagger-ui)
- [e-Gov Laws XML bulk
  download](https://laws.e-gov.go.jp/bulkdownload/)
- [e-Gov Laws update list](https://laws.e-gov.go.jp/update/)
- [e-Gov registered-law counts and source
  categories](https://laws.e-gov.go.jp/registdb/)
- [Law kinds and law
  IDs](https://laws.e-gov.go.jp/docs/law-data-basic/607318a-lawtypes-and-lawid/)
- [Law amendments and revision
  IDs](https://laws.e-gov.go.jp/docs/law-data-basic/da91fe9-law-revisions/)
- [Law structure and
  XML](https://laws.e-gov.go.jp/docs/law-data-basic/8ebd8bc-law-structure-and-xml/)
- [e-Gov Laws alpha-documentation
  notice](https://laws.e-gov.go.jp/docs/)
- [e-Gov terms](https://www.e-gov.go.jp/terms)
- [Public Data License
  1.0](https://www.digital.go.jp/resources/open_data/public_data_license_v1.0)
- [e-Gov Laws news](https://laws.e-gov.go.jp/news/)

## Related OLK documents

- [Japan jurisdiction profile](../jurisdictions/japan.md)
- [ADR 0007: Use Source-Role Evidence Chains for Japanese
  Legislation](../adr/0007-use-source-role-evidence-chains-for-japanese-legislation.md)
- [ADR 0001: Separate Legal Materials from Source
  Documents](../adr/0001-separate-legal-materials-from-source-documents.md)
- [ADR 0002: Define Legal Material Version
  Semantics](../adr/0002-define-legal-material-version-semantics.md)
- [ADR 0003: Derive Legal State from Sourced
  Effects](../adr/0003-derive-legal-state-from-sourced-effects.md)
- [ADR 0005: Model Consolidation as a Derived
  Expression](../adr/0005-model-consolidation-as-a-derived-expression.md)
