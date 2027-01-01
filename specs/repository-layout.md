---
title: Repository Layout
status: built (phase 1 - uplink-upd)
owner: jeylordjuls
source_anchors:
  - Cargo.toml
  - core/Cargo.toml
  - mcp-kit/Cargo.toml
  - adapters/upd-crs/Cargo.toml
  - servers/uplink-upd/Cargo.toml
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
├── branding/              # UPLink brand tokens, Interlock Chain SVG logo, and favicon
├── docs/                  # Static GitHub Pages API Explorer
├── learning/              # UP campus API research notes (9 campuses)
├── .githooks/             # pre-commit rustfmt hook (installed via `make hooks`)
├── .github/workflows/     # ci.yml, security.yml, pages.yml
├── .cursor/rules/         # always-apply repository rules
├── .cursor/skills/        # reusable task playbooks
├── specs/                 # FLAT — specs/<name>.md, no subfolders
├── scripts/               # check-domain-purity.sh, check-specs.sh, check-cargo-lock.sh, build-pages.sh
├── core/                  # uplink-core: domain + port traits, NO I/O
├── mcp-kit/               # uplink-mcp-kit: sole crate depending on pinned `rmcp`
├── adapters/              # outbound port implementations grouped by platform
│   └── upd-crs/           # uplink-adapter-upd-crs: UP Diliman CRS HTML/iCal adapter
└── servers/               # thin per-campus MCP server binaries (composition roots)
    └── uplink-upd/        # uplink-upd: UP Diliman STDIO MCP server
```

## Crate membership

Built today:
- `core` (`uplink-core`)
- `mcp-kit` (`uplink-mcp-kit`)
- `adapters/upd-crs` (`uplink-adapter-upd-crs`)
- `servers/uplink-upd` (`uplink-upd`)

Planned:
- `adapters/amis/` (UPLB, UP Baguio, UP Cebu, UP Tacloban)
- `adapters/moodle/` (UPOU, UP Tacloban)
- `adapters/wp-rest/` (UPOU, UPV, UPM, UPMin)
- Thin `servers/uplink-<campus>/` binaries wired to those adapters

## Related specs

- `hexagonal-architecture.md`
- `campus-mcp-architecture.md`
- `mcp-conventions.md`
