---
name: schema-design
description: Design or review jurisdiction-neutral Open Legal Knowledge schemas and domain models. Use for legal materials, versions, language expressions, consolidations, source documents, provisions, courts, cases, citations, authority, legal effects, applicability, provenance, source adapters, or persistence representations.
---

# Legal Schema Design

1. Define the use cases and point-in-time questions before proposing types or
   tables.
2. Inspect accepted decisions and existing terminology.
3. Separate:
   - Source documents from normalized legal materials
   - Stable identities from versions
   - Content versions from language expressions and serializations
   - Official content states from derived consolidations
   - Legal-material identity from legal role or classification
   - Provisions from provision versions
   - Cases and decisions from assessments of precedent or authority
   - Source facts from derived analysis
4. Give distinct semantics to enactment, promulgation, commencement,
   expiration, source-update, retrieval, and query-as-of dates.
5. Ensure every normalized or derived record can reach its original source and
   provenance.
6. Model unknown, partial, disputed, future, expired, and retrospective states
   without inventing facts.
7. Keep country-, legal-system-, jurisdiction-, language-, court-, citation-,
   and source-specific concepts outside the neutral core unless represented
   through extensible identifiers or explicit extension points.
8. Test the proposal against at least two materially different jurisdictions or
   explain why that comparison is not yet possible.
9. Document invariants, rejected alternatives, migration implications, and
   unresolved questions in English before recommending implementation.
