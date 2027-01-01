---
name: add-adapter
description: >-
  Add a port, outbound adapter, or MCP server crate to UPLinkMCP's hexagonal
  layout. Use when new code needs the filesystem, network, a subprocess,
  credential storage, or the MCP SDK (`rmcp`).
---

# Add a port, adapter, or MCP server

`uplink-core` holds the domain and port traits and does no I/O. Adapters do the I/O behind those traits. `scripts/check-domain-purity.sh` fails `make check` when `core/src/domain/` reaches for `tokio`, `reqwest`, `std::fs`, `std::net`, or `std::process`.

## Steps

1. Read `specs/hexagonal-architecture.md`, `specs/mcp-conventions.md`, and the matching leaf in `specs/AGENTS.md`. If the behavior is not in a leaf, write it first (`.cursor/skills/spec-authoring/SKILL.md`).
2. Define domain types, validation rules, and errors in `core/src/domain/`, pure and unit-tested there.
3. Add or extend the port trait in `core/src/ports/<name>.rs`, exported from `core/src/ports/mod.rs`.
4. Implement the adapter in `adapters/<system>/` (named for how it works, e.g. `HttpScheduleClient`):
   - Use `reqwest` with `rustls` (never `native-tls`).
   - Do not import or call sibling adapters directly.
   - Redact secrets, tokens, cookies, and student PII in errors and `tracing` output.
   - Return typed errors with actionable context that the server can translate into structured MCP `ToolError` responses.
5. Expose tools from `servers/<name>/`:
   - Depend on `mcp-kit` (not `rmcp` directly) so tool registration, `read_only` filtering, and stdio/HTTP transport stay consistent.
   - Wire concrete adapters once in the server's composition root (`servers/<name>/src/main.rs`).
6. Test at the boundary:
   - Use-cases and validation against in-memory fake ports (enabled from `[dev-dependencies]` via `uplink-core = { workspace = true, features = ["testing"] }` once shared doubles exist).
   - Adapters against `tempfile` or mock HTTP/scripted runners — never live UP services or real user credentials.
7. Register any new crate in the workspace `Cargo.toml` and in `specs/repository-layout.md` in the same change.

## Check

- `make purity` and `make lint` pass.
- `uplink-core` gained no I/O, HTTP, or `rmcp` dependency, and no adapter is imported from `core/`.
- Mutating tools respect `read_only` mode and fail-closed defaults live in the domain, not only in the adapter.
