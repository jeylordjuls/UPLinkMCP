---
title: Open Decisions
status: draft
owner: jeylordjuls
source_anchors: []
---

## Summary

Unresolved architectural and product decisions. Until a decision is finalized,
implementations follow the stated assumption.

## Decisions

### D1 — First MCP server scope
- **Question**: Which UP academic workflow/service should the first `servers/<name>` crate target?
- **Assumption**: TBD — author a dedicated `specs/<server>.md` leaf before creating `servers/<name>/`.

### D2 — Transports beyond STDIO
- **Question**: Which servers need Streamable HTTP in addition to STDIO, and what auth/bind rules apply?
- **Assumption**: Start with STDIO only in `mcp-kit`; bind any future local HTTP transport to loopback by default with explicit opt-in auth.

### D3 — Credential and session storage
- **Question**: How should user credentials/tokens for UP services be supplied and stored (env vars, OS keyring, encrypted file)?
- **Assumption**: Never persist plaintext credentials on disk or in logs; accept ephemeral runtime configuration behind a `CredentialStore` port until decided.

### D4 — `rmcp` version pin
- **Question**: Which exact `rmcp` release should `mcp-kit` pin when created?
- **Assumption**: Pin an exact version (e.g. `=x.y.z`) inside `mcp-kit/Cargo.toml` when scaffolding `mcp-kit`, matching the current audited release at that time.

## Related specs

- `mcp-conventions.md`
- `repository-layout.md`
