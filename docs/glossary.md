---
status: draft
last-reviewed: 2026-07-29
---

# Glossary

This document will become the canonical vocabulary for OLK. Definitions remain
draft until their modelling implications have been reviewed.

## Initial terms

### Country

A sovereign state or other country-level political entity. A country is not
necessarily equivalent to a jurisdiction or a legal system.

### Jurisdiction

The legal authority or territorial, institutional, or subject-matter scope
within which a body of law applies. A country can contain multiple
jurisdictions, and a jurisdiction can participate in a broader legal framework.

### Legal system

The institutions, sources of law, procedures, and legal traditions through
which law is created, interpreted, and applied. Multiple legal systems may
operate within one country or jurisdiction.

### Source

An authority, publisher, service, repository, or dataset from which OLK obtains
legal information.

### Source document

Material retrieved from a source in its original representation, together with
the metadata required to verify its origin and integrity.

### Legal document

A normalized OLK identity for a legal instrument, decision, guidance document,
or other legal material. It is distinct from both its source representation and
its individual versions.

### Legal document version

A particular version or temporal state of a legal document.

### Provision

An addressable structural unit within a legal document, such as an article,
section, paragraph, or item. The exact hierarchy and terminology may be
jurisdiction-specific.

### Effective period

The period during which a legal rule or version has legal effect. It must not be
confused with publication, source-update, retrieval, or query dates.

### Provenance

The information needed to trace a record or assertion back to its source,
including origin, retrieval details, transformations, and integrity evidence.

### Case

A matter handled by a court or tribunal. A case may have one or more decisions
and is not automatically a precedent.

### Decision

A judgment, order, opinion, or other determination made within a case.

### Precedent

A legal characterization of the authority or relevance of a decision within a
particular legal context. OLK models this separately from the existence of the
case or decision.

## Open terminology questions

- Whether `LegalDocument` should cover every collected legal material or only
  formally issued instruments.
- Whether `Provision` is sufficiently neutral across legislative, judicial, and
  administrative materials.
- How to name source assertions, normalized assertions, and derived assertions.
