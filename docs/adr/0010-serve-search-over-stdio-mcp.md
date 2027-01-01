---
status: accepted
date: 2027-01-01
last-reviewed: 2027-01-01
---

# ADR 0010: Serve Search over Stdio MCP

## Status

Accepted. The maintainer asked for a local stdio MCP server that reuses the
existing CLI functions.

## Date

2027-01-01.

## Context

The first release plan includes `olk mcp`, a stdio server that lets an AI
client call the same search, show, and issue lookup functions as the CLI.
Search currently spends most of a one-shot CLI invocation loading the embedding
model. A resident process can load that model once.

## Decision

`olk mcp` is a stdio MCP server implemented with the official Rust SDK `rmcp`
3.17.1. crates.io lists that crate as Apache-2.0. The upstream repository is in
a transition from MIT to Apache-2.0; remaining MIT contributions stay MIT.

The server exposes three tools:

- `search`
- `show`
- `get_issue`

Each tool calls the existing `olk-core` functions. The MCP layer adds transport,
JSON shaping, and citation fields. It does not reimplement ranking.

The embedding runtime is loaded once when the process starts. If the model or
vectors are unavailable, the server still starts and searches with issue
triggers and FTS only.

Every tool result includes source URLs. Server instructions state that OLK does
not provide legal advice.

## Alternatives considered

### A hand-written JSON-RPC loop

Rejected. The official SDK already implements the MCP lifecycle and tool
schema.

### Load the model on the first search

Rejected. Startup is the right place to pay the model-load cost for a resident
server.

## Consequences

- Clients can keep one `olk mcp` process and search without reloading the model.
- `cargo test` covers initialize, tools/list, and tools/call without the model.
- A missing database or issue catalogue still prevents startup.

## Legal-data and provenance implications

Search hits keep the stored source URL, revision id, and content hash. The
server also returns the public e-Gov law page for the current Japanese source.
Issue results include the catalogue source citations. Scores are ranking
signals, not legal conclusions.

## Jurisdiction neutrality

The MCP tools call the jurisdiction-neutral core. The e-Gov page URL is a
source-specific citation helper for the current Japanese corpus.

## Reversibility and migration notes

The CLI commands remain available. Removing `olk mcp` does not change stored
data. Replacing `rmcp` would be a transport change only.
