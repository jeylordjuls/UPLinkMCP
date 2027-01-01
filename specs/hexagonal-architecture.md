---
title: Hexagonal Architecture
status: built (skeleton)
owner: jeylordjuls
source_anchors:
  - core/Cargo.toml
  - core/src/lib.rs
  - scripts/check-domain-purity.sh
---

## Summary

UPLinkMCP uses a strict hexagonal (ports and adapters) layout. `uplink-core`
contains the domain model, validation rules, typed errors, and port traits.
Outbound adapters live in `adapters/<system>/`, the shared MCP harness lives in
`mcp-kit/`, and each runnable server binary lives in `servers/<name>/`.
`uplink-core` declares **no I/O, async runtime, HTTP, or MCP SDK dependency** —
enforced in CI by `scripts/check-domain-purity.sh`.

## Layer diagram

```text
┌────────────────────────────────────────────────────────┐
│  servers/<name> (composition root, CLI / entry point)  │
│            │                         │                 │
│  ┌─────────▼──────────┐    ┌─────────▼──────────────┐  │
│  │  mcp-kit           │    │  adapters/<system>     │  │
│  │  (rmcp transport,  │    │  (HTTP, storage, auth) │  │
│  │   tool dispatch)   │    │                        │  │
│  └─────────┬──────────┘    └─────────┬──────────────┘  │
│            │                         │                 │
│  ┌─────────▼─────────────────────────▼──────────────┐  │
│  │  uplink-core: domain + port traits               │  │
│  │  (no I/O — enforced by check-domain-purity.sh)   │  │
│  └──────────────────────────────────────────────────┘  │
└────────────────────────────────────────────────────────┘
```

## Domain purity rule

`scripts/check-domain-purity.sh` checks:

1. `core/Cargo.toml` declares no runtime, I/O, HTTP, or MCP SDK dependency.
2. No file under `core/src/domain/` imports a forbidden module.

Forbidden: `tokio`, `axum`, `hyper`, `reqwest`, `tower`, `async-trait`, `rmcp`,
`std::fs`, `std::net`, `std::process`.

## Requirements

**When** a dependency on an I/O, async runtime, HTTP, or MCP SDK crate appears
in `core/Cargo.toml` or `core/src/domain/`:
**Then** `make check` fails with a clear message.

**When** a new external UP service or storage system is integrated:
**Then** its port lives in `core/src/ports/` and its adapter lives in
`adapters/<system>/` without importing sibling adapters or leaking SDK types
into `uplink-core`.

## Related specs

- `repository-layout.md`
- `mcp-conventions.md`
- `glossary.md`
