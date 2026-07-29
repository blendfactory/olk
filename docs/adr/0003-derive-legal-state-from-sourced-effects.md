---
status: accepted
date: 2026-07-29
last-reviewed: 2026-07-29
---

# ADR 0003: Derive Legal State from Sourced Effects

## Status

Accepted.

## Date

2026-07-29.

## Context

[ADR 0002](0002-define-legal-material-version-semantics.md) separates content
versions from commencement, expiration, applicability, and other changes in
legal state.

A single stored status or one effective date cannot represent:

- Promulgated material that has not commenced
- Partial or staged commencement
- Different effect periods for individual provisions
- Suspension and later resumption
- Fixed-term or conditional expiration
- Retrospective effect
- Territorial, personal, subject-matter, or event-based applicability
- Information learned after the legal time to which it applies
- Unknown, disputed, or conflicting source claims

Effectiveness and applicability are also distinct. A material can be in force
before it applies to a specified class of subjects or events.

## Decision

OLK will not store one mutable `LegalState` value as authoritative source data.
It will preserve sourced facts and derive a `LegalStateSnapshot` for a specific
query context.

The core model will distinguish:

- `LegalEffectEvent`: a sourced event or legally recognized condition that
  establishes or changes a legal effect.
- `EffectPeriod`: a half-open interval `[from, until)` for a specified effect,
  subject, and scope.
- `ApplicabilityRule`: sourced temporal, territorial, personal,
  subject-matter, or conditional applicability.
- `LegalStateSnapshot`: a derived query result with its supporting evidence and
  uncertainty.

Events and periods can target a `LegalMaterialVersion`, `ProvisionVersion`, or
another addressable subject. OLK will not require one effect period for an
entire material when its provisions differ.

Event types may include enactment, promulgation, publication, commencement,
suspension, resumption, repeal, expiration, annulment, and revival. This is an
extensible vocabulary, not a closed universal enumeration.

Every state query has at least:

- `as_of`: the legal-time reference at which effect or applicability is
  evaluated.
- `known_as_of`: the knowledge-time boundary limiting which information OLK may
  use.
- `scope`: the relevant territorial, personal, subject-matter, event-based, or
  other applicability context.

`AsOf`, `KnownAsOf`, and `RetrievedAt` are distinct. Retrospective effect can
begin before OLK could know about it.

Initial applicability modelling may combine structured scope fields with
preserved source text. OLK will not claim that every legal condition is
machine-executable.

## Alternatives considered

### Store one status enum on each legal material

Rejected because partial commencement and provision-level differences cannot
be represented without losing their basis and scope.

### Store one effective period on each material version

Rejected because the effect type, subject, and scope would be ambiguous, and
different provisions can have different periods.

### Treat applicability as part of effectiveness

Rejected because material may be in force but not yet or not universally
applicable.

### Use only one point-in-time query parameter

Rejected because retrospective rules and later-discovered evidence require
separate legal time and knowledge time.

### Require fully executable applicability expressions

Rejected for the initial model because legal applicability can depend on
jurisdiction-specific concepts, facts, exceptions, and interpretation. Source
text and uncertainty must remain representable.

## Consequences

- Point-in-time results are derived snapshots, not unqualified stored facts.
- Query APIs must accept legal time, knowledge time, and scope.
- Material-level summaries may report partial, unknown, or disputed states.
- Provision-level events and effect periods are first-class.
- Effect and applicability types require extensible identifiers.
- The same content version can produce different snapshots for different times,
  scopes, or knowledge boundaries.
- Indexes and caches may store derived snapshots for performance, but they must
  remain reproducible from sourced inputs and query parameters.

## Legal-data and provenance implications

- Every event, period, applicability rule, and derived snapshot remains
  traceable to its source and transformation history.
- Event occurrence time and legal-effect time remain distinct.
- Conflicting source claims are preserved and surfaced as uncertainty or
  dispute rather than silently resolved.
- A changed source value does not overwrite earlier knowledge-time history.
- Retrospective effects retain both their earlier legal time and later
  provenance or discovery time.

## Jurisdiction neutrality

The core does not prescribe one country's commencement, repeal, suspension,
revival, or applicability rules. Jurisdiction profiles define which events and
conditions have legal effect and how their scope is interpreted.

Japan's staged commencement and commencement by later order can be represented
without becoming universal core procedures. Likewise, a legal framework that
distinguishes entry into force from application can preserve both concepts.

## Reversibility and migration notes

No persisted schema or public API exists, so adoption has no current migration
cost.

Future jurisdiction extensions can add event and scope types without replacing
the core evidence model. If a future implementation materializes snapshots,
they remain disposable derived data and must not become the sole source of
legal-state history.
