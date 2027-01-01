---
title: Glossary
status: built (skeleton)
owner: jeylordjuls
source_anchors: []
---

## Summary

Canonical names used across code, MCP tool schemas, specs, and commit scopes.

## Terms

- **UPLinkMCP** — this repository and collection of Rust-based MCP servers for UPLink.
- **Core (`uplink-core`)** — pure domain crate holding models, validation rules, typed errors, and port traits with no I/O or async runtime.
- **Port** — trait in `core/src/ports/` representing an external capability required by domain logic or use-cases.
- **Adapter** — outbound implementation of one or more ports under `adapters/<system>/`.
- **MCP harness (`mcp-kit`)** — shared crate that encapsulates the pinned `rmcp` SDK, server startup options, tool registration, `read_only` gating, and error mapping.
- **MCP server (`servers/<name>`)** — composition root crate/binary exposing one cohesive group of UP workflows over MCP.
- **Read-only mode** — server runtime flag (`read_only`) that omits mutating, destructive, or sensitive write tools regardless of profile.
- **Tool** — an MCP tool callable by an AI assistant, named `<domain>_<action>` in `snake_case`.

## Related specs

- `hexagonal-architecture.md`
- `repository-layout.md`
- `mcp-conventions.md`
