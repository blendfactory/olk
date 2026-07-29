---
kind: agents
---

# Open Legal Knowledge Agent Guidelines

## Communication

- Communicate with the agent user in the language used by that user.
- If the user changes languages, follow the language of the current request.
- Write repository artifacts in English, including code comments, documentation,
  commit messages, issues, pull requests, review comments, and release notes.
- Preserve source-language legal text when quoting or storing original material.
  Provide an English explanation separately when needed.

## Project principles

- Keep the core jurisdiction-neutral. Do not embed concepts specific to one
  country, territory, legal system, or jurisdiction directly in the core model.
- Keep source-specific and jurisdiction-specific behavior behind explicit
  adapters or extensions.
- Make provenance a first-class requirement. Derived information must remain
  traceable to its source material.
- Do not treat AI output, embeddings, search rankings, or inferred metadata as
  authoritative legal text.
- Do not provide legal advice or make final determinations of legality.
- Keep code licensing separate from source-data licensing and reuse conditions.
- Model a case separately from assessments of precedent, authority, or binding
  effect.
- Keep promulgation, enactment, commencement, expiration, source update,
  retrieval, and query-as-of dates semantically distinct.

## Documentation-first workflow

- Determine whether a request is for research, design, documentation, or
  implementation before changing files.
- During the current project phase, prefer research and documented decisions
  over implementation unless the user explicitly requests code.
- Document purpose, boundaries, alternatives, consequences, and open questions
  before implementing a major architectural decision.
- Do not present proposals as accepted decisions or planned work as completed.
- Keep the README concise; place detailed decisions and research in focused
  documents under `docs/`.
- Record durable architectural decisions as ADRs.
- Include a status and last-reviewed date in documents whose accuracy can age.

## Legal-data safety

- Record source identity, canonical URL, retrieval time, source update time when
  available, content hash, parser version, jurisdiction, and reuse policy.
- Preserve original source bytes without silent rewriting.
- Represent unavailable or uncertain legal attributes explicitly; do not fill
  them using unsupported inference.
- Confirm terms, licensing, redistribution rights, and collection constraints
  before acquiring or publishing a dataset.
- Do not interpret robots.txt as permission to reuse or redistribute data.
- Distinguish facts stated by a source from OLK normalization and later analysis.

## Research

- Prefer primary and authoritative sources.
- Record source URLs and the date on which time-sensitive information was
  checked.
- Clearly distinguish sourced facts, inferences, recommendations, and unresolved
  questions.
- Identify draft or unstable specifications and revalidate them before relying
  on them in implementation.

## Changes and commits

- Keep changes focused and preserve unrelated user work.
- Do not resolve open design decisions without user agreement.
- Use Conventional Commits for every commit:
  `<type>[optional scope]: <description>`.
- Use an appropriate type such as `docs`, `feat`, `fix`, `refactor`, `test`,
  `build`, `ci`, or `chore`.
- Write commit subjects in imperative English without a trailing period.
