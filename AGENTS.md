# UPLinkMCP — agent routing

UPLinkMCP is a collection of Rust-based Model Context Protocol (MCP) servers
for UPLink, enabling AI assistants to securely interact with UP academic
workflows, schedules, and student services.

## What is built

| Area | Status |
|---|---|
| Cargo workspace | **built** |
| `uplink-core` (`core/`) — domain + port traits | **built** |
| Shared MCP harness (`mcp-kit/`) | **built** (`rmcp = "=3.15.0"`) |
| UP Diliman CRS adapter (`adapters/upd-crs/`) | **built** (read-only HTML + iCal) |
| UP Diliman MCP binary (`servers/uplink-upd/`) | **built** (unprefixed STDIO tools) |
| AMIS / Moodle / WP REST adapters | planned |
| Specs routing index (`specs/`) | **built** |
| CI + security + Pages workflows (`.github/workflows/`) | **built** |

## Vocabulary

- **UPLinkMCP** — this repository and collection of Rust MCP servers
- **Core (`uplink-core`)** — pure domain types, validation rules, errors, and port traits; zero I/O or async runtime dependencies
- **Port** — a trait in `core/src/ports/` defining a boundary to external systems (HTTP APIs, storage, credentials, clocks)
- **Adapter** — an outbound implementation of a port in `adapters/<system>/` (never calls sibling adapters directly)
- **MCP harness (`mcp-kit`)** — shared crate that owns the pinned `rmcp` dependency, transport entry points, `ServerOptions`, `read_only` filtering, and tool dispatch
- **MCP server (`servers/<name>`)** — a composition root binary/crate wiring adapters and use-cases into `mcp-kit`
- **Tool** — an MCP tool exposed by a server, named `<domain>_<action>` in snake_case with explicit JSON schema and fail-closed validation
- **Read-only mode** — server option (`read_only`) that omits mutating, destructive, or sensitive write tools regardless of profile

## Before editing

1. Read [`specs/AGENTS.md`](specs/AGENTS.md) — the routing index, a Condition
   and Signals per spec — and open the leaf whose condition matches.
2. Specs are flat: `specs/<name>.md`. Do not add subfolders.
3. When a spec and the code disagree, change the code to match the spec, or
   change the spec first when the intent changed.
4. Read [`.cursor/skills/spec-authoring/SKILL.md`](.cursor/skills/spec-authoring/SKILL.md)
   when adding or rewriting a spec. Read
   [`.cursor/skills/add-adapter/SKILL.md`](.cursor/skills/add-adapter/SKILL.md)
   when new code needs the filesystem, network, a subprocess, or credential storage.

## Commits, branches, and pull requests

Name them with Conventional Commits:
[`.cursor/rules/conventional-commits.mdc`](.cursor/rules/conventional-commits.mdc).
Pull requests follow
[`.cursor/rules/pull-requests.mdc`](.cursor/rules/pull-requests.mdc) and
[`.cursor/skills/create-pr/SKILL.md`](.cursor/skills/create-pr/SKILL.md).

## How to verify

```bash
make check   # lock + fmt-check + build + test + clippy -D warnings + domain purity + specs
```

CI (`.github/workflows/ci.yml`) runs the same checks on `ubuntu-latest`, so keep
the two in step. `.github/workflows/security.yml` runs `cargo audit` and CodeQL
for GitHub Actions.

Run `make hooks` once per clone: it installs a pre-commit hook that rustfmts
staged `.rs` files so commits stay `cargo fmt --check` clean.

## GitHub and `gh`

Working on this repository, use `gh` (`github.com/jeylordjuls/UPLinkMCP`).

## Architecture reference

The layering rules this repo enforces live in
[`specs/hexagonal-architecture.md`](specs/hexagonal-architecture.md), and
`scripts/check-domain-purity.sh` fails `make check` when they are broken.
