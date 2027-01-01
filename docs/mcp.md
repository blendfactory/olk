---
status: active
last-reviewed: 2027-01-01
---

# MCP server

`olk mcp` serves the same search, show, and issue lookup functions as the CLI
over the Model Context Protocol on stdio. The process loads the local embedding
model once at startup. Later searches reuse that runtime.

The server returns cited provisions and issue records. It does not provide legal
advice or determine legality.

## Tools

- `search`: specification text, optional `top_k`, optional `law_ids`. Each hit
  includes the law id, path, heading, score, matched issue ids, source URL, and
  e-Gov law page.
- `show`: provision text for a law id and optional path, with source provenance.
- `get_issue`: one catalogue issue, including linked provisions and sources.

Run `olk sync` before starting the server.

## Client registration

Claude Code, from the repository root after `cargo build --release`:

```json
{
  "mcpServers": {
    "olk": {
      "command": "./target/release/olk",
      "args": ["mcp"]
    }
  }
}
```

The same command and arguments work in other stdio MCP clients. Pass `--db` and
`--issues` before `mcp` when the defaults are not correct.
