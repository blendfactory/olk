---
status: active
last-reviewed: 2026-07-29
---

# Jurisdictions

This directory documents legal structures and modelling considerations that are
specific to a jurisdiction.

Use the [jurisdiction profile template](profile-template.md) when starting a
profile. A profile is a documented legal context, not an assertion that the
jurisdiction is a country, territory, or legal system.

A jurisdiction profile may cover:

- Scope and relationship to countries, territories, and legal systems
- Sources and hierarchy of law
- Legislative and regulatory document types
- Enactment, promulgation, commencement, amendment, and expiration
- Court and tribunal structures
- Citation practices
- Treatment of precedent and authority
- Official languages and multilingual publication
- Temporal, territorial, and subject-matter applicability
- Concepts that require an extension rather than inclusion in the neutral core

## Profiles

- [Japan](japan.md) — Draft reference profile.

Use stable, recognizable English identifiers for filenames:

```text
japan.md
england-and-wales.md
european-union.md
```

Source-specific API and licensing details belong in
[`docs/sources/`](../sources/README.md), not in jurisdiction profiles.

Country, jurisdiction, legal system, and territory have separate
responsibilities under
[ADR 0006](../adr/0006-separate-legal-context-from-geographic-and-applicability-scope.md).
Record relationships among them as provenance-backed, time-scoped assertions,
not as an assumed universal hierarchy.
