---
title: Repository Layout
status: built (skeleton)
owner: jeylordjuls
source_anchors:
  - Cargo.toml
  - core/Cargo.toml
  - rust-toolchain.toml
---

## Summary

```text
UPLinkMCP/
├── AGENTS.md              # agent routing entry point
├── CLAUDE.md              # thin router → AGENTS.md
├── Cargo.toml             # workspace and dev/release profiles
├── Makefile               # check = lock + fmt-check + build + test + lint + purity + specs
├── rust-toolchain.toml    # pinned Rust channel, rustfmt, and clippy
├── .githooks/             # pre-commit rustfmt hook (installed via `make hooks`)
├── .github/workflows/     # ci.yml + security.yml (ubuntu-latest)
├── .cursor/rules/         # always-apply repository rules
├── .cursor/skills/        # reusable task playbooks
├── specs/                 # FLAT — specs/<name>.md, no subfolders
├── scripts/               # check-domain-purity.sh, check-specs.sh, check-cargo-lock.sh
├── core/                  # uplink-core: domain + port traits, NO I/O
├── mcp-kit/               # (planned) shared rmcp harness, options, read_only, tool specs
├── adapters/              # (planned) outbound port implementations per external system
│   └── <system>/
└── servers/               # (planned) thin MCP server binaries / composition roots
    └── <name>/
```

## Crate membership

Built today:
- `core` (`uplink-core`)

Planned (add to workspace `Cargo.toml` and here in the same PR):
- `mcp-kit` — sole crate depending on `rmcp` directly
- `adapters/<system>` — outbound HTTP/storage/auth adapters depending on `uplink-core`
- `servers/<name>` — runnable MCP server binaries depending on `uplink-core`, `mcp-kit`, and the adapters they wire

## Related specs

- `hexagonal-architecture.md`
- `mcp-conventions.md`
