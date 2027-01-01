---
title: Open Decisions
status: active
owner: jeylordjuls
source_anchors:
  - specs/campus-mcp-architecture.md
---

## Summary

Architectural and product decisions. Resolved items link to their owning spec.

## Decisions

### D1 — First MCP server scope *(resolved)*
- **Decision**: Phase 1 targets **UP Diliman CRS** via `servers/uplink-upd/` + `adapters/upd-crs/` (zero-auth read-only tools, unprefixed names). See `campus-mcp-architecture.md`.

### D2 — Transports beyond STDIO *(resolved for v1)*
- **Decision**: v1 ships **STDIO only** in `mcp-kit/`. Any future local HTTP transport must bind to loopback by default with explicit opt-in auth.

### D3 — Credential and session storage *(open)*
- **Question**: How should user credentials/tokens for authenticated UP services (AMIS, Moodle, CRSIS) be supplied and stored (env vars, OS keyring, encrypted file)?
- **Assumption**: Never persist plaintext credentials on disk or in logs; accept ephemeral runtime configuration behind a `CredentialStore` port until decided.

### D4 — `rmcp` version pin *(resolved)*
- **Decision**: Pin `rmcp = "=3.15.0"` exclusively inside `mcp-kit/Cargo.toml`.

## Related specs

- `campus-mcp-architecture.md`
- `mcp-conventions.md`
- `repository-layout.md`
