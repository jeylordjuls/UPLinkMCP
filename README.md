<p align="center">
  <img src="branding/logo.svg" alt="UPLink" width="96" height="96" />
</p>

<h1 align="center">UPLink</h1>

<p align="center">
  Connect AI assistants securely to University of the Philippines academic workflows, schedules, and student services.<br/>
  Built as thin per-campus Rust <strong>Model Context Protocol (MCP)</strong> servers sharing pure domain logic and platform adapters.
</p>

<p align="center">
  <a href="https://jeylordjuls.github.io/UPLinkMCP/"><strong>Browse UP Campus API Explorer →</strong></a>
</p>

---

## Overview

**UPLink** (repository `UPLinkMCP`) ships **one thin STDIO MCP binary per UP campus** (`servers/uplink-<campus>/`) backed by shared platform adapters (`adapters/<platform>/`), a single pinned `rmcp` harness (`mcp-kit/`), and a pure domain/ports core (`uplink-core`). Tool names are **unprefixed** (`course_search`, `schedule_list`, `calendar_list_events`, `announcements_list`) because each server instance targets one campus.

The first server — **`uplink-upd` (UP Diliman)** — is **built and ready to use** with zero authentication required.

> [!NOTE]
> Unofficial community project — not affiliated with or endorsed by the University of the Philippines. Research notes come from read-only inspection of public web pages and public frontend bundles; no credentials, session cookies, or student PII are stored in this repository.

## Available MCP Servers

| Campus | Binary | Status | Auth | Notes |
|---|---|---|---|---|
| **UP Diliman** | `uplink-upd` | **Built** | None (public CRS) | Schedules, course catalog, `.ics` calendar, announcements |
| **UP Los Baños** | `uplink-uplb` | Planned (`adapters/amis/`) | TBD (`D3`) | AMIS v5.5.6 JSON REST |
| **UP Baguio** | `uplink-upb` | Planned (`adapters/amis/`) | TBD (`D3`) | AMIS JSON REST |
| **UP Cebu** | `uplink-upcebu` | Planned (`adapters/amis/`) | TBD (`D3`) | AMIS v2.1.1 JSON REST |
| **UP Tacloban** | `uplink-uptacloban` | Planned (`adapters/amis/` + `moodle/`) | TBD (`D3`) | AMIS v2 + Moodle WS |
| **UP Open University** | `uplink-upou` | Planned (`adapters/moodle/` + `wp-rest/`) | Moodle token / None (WP) | MyPortal Moodle + Registrar WP REST |
| **UP Visayas** | `uplink-upv` | Planned (`adapters/wp-rest/` + CRSIS) | None (WP) / Session | CRSIS + 218-route WP/Events REST |
| **UP Manila** | `uplink-upm` | Planned (`adapters/wp-rest/` + OUR) | None (WP/OUR) | Drupal 11 OUR + 654-route WP REST |
| **UP Mindanao** | `uplink-upmin` | Planned (`adapters/wp-rest/`) | None (WP) | 337-route WP/Events REST |

### Tools in `uplink-upd`

All tools are read-only and return structured JSON (or a safe `{ code, message, retryable }` error envelope on failure):

| Tool | Parameters | Description |
|---|---|---|
| `course_search` | `{ "query": "CS 10" }` | Search the UP Diliman CRS course catalog by prefix or number |
| `schedule_list` | `{ "term_id": "120262", "query": "CS 10" }` | List class offerings, slots, demand, and schedule details for a term |
| `calendar_list_events` | `{ "term_id": "120262" }` | List academic calendar events from the official CRS `.ics` feed |
| `announcements_list` | `{ "limit": 10 }` | List recent public UP Diliman CRS announcements (`1..=50`) |

## Build

Requires the pinned Rust toolchain in `rust-toolchain.toml` (**Rust `1.100.1`**, with `rustfmt` and `clippy`). If you use `rustup`, it selects the pinned channel automatically.

```bash
git clone https://github.com/jeylordjuls/UPLinkMCP.git
cd UPLinkMCP
cargo build --locked --release -p uplink-upd
```

The compiled binary will be at:

- **macOS / Linux:** `<repo-path>/target/release/uplink-upd`
- **Windows:** `<repo-path>\target\release\uplink-upd.exe`

You can verify the binary runs cleanly:

```bash
./target/release/uplink-upd --help
# uplink-upd [--read-only] [--base-url <url>]
```

Optional flags:
- `--read-only`: disables mutating tools (future write-capable servers) at registration and dispatch.
- `--base-url <url>`: overrides the upstream base URL (useful for testing against a local stub).

## Setup in AI Tools

Replace `/ABS/PATH/TO/UPLinkMCP/target/release/uplink-upd` with the absolute path to your built binary.

### Cursor

Add to `~/.cursor/mcp.json` (global) or `.cursor/mcp.json` (per project), then reload Cursor or enable it under **Settings → MCP**:

```json
{
  "mcpServers": {
    "uplink-upd": {
      "command": "/ABS/PATH/TO/UPLinkMCP/target/release/uplink-upd",
      "args": ["--read-only"]
    }
  }
}
```

### Claude Code

Register via the CLI:

```bash
claude mcp add uplink-upd -- /ABS/PATH/TO/UPLinkMCP/target/release/uplink-upd --read-only
```

Or check `.mcp.json` in your project root:

```json
{
  "mcpServers": {
    "uplink-upd": {
      "command": "/ABS/PATH/TO/UPLinkMCP/target/release/uplink-upd",
      "args": ["--read-only"]
    }
  }
}
```

### Claude Desktop

Add to your config file and restart Claude Desktop:
- **macOS:** `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows:** `%APPDATA%\Claude\claude_desktop_config.json`
- **Linux:** `~/.config/Claude/claude_desktop_config.json`

```json
{
  "mcpServers": {
    "uplink-upd": {
      "command": "/ABS/PATH/TO/UPLinkMCP/target/release/uplink-upd",
      "args": ["--read-only"]
    }
  }
}
```

### Other MCP Clients (VS Code, Windsurf, Cline, x2, etc.)

Any client supporting **STDIO MCP servers** can use the standard config above:
- **Transport:** `stdio`
- **Command:** `/ABS/PATH/TO/UPLinkMCP/target/release/uplink-upd`
- **Args:** `["--read-only"]`

> [!TIP]
> Logs are written exclusively to `stderr` so `stdout` stays reserved for MCP JSON-RPC frames. Set `RUST_LOG=debug` in the server's `env` block if you want verbose diagnostics.

### Example Prompts to Try

- *"Search UP Diliman's course catalog for `CS 11` and summarize what it covers."*
- *"List `CS 10` class schedules for term `120262` and compare available slots vs demand."*
- *"Show upcoming deadlines from UP Diliman's academic calendar for `120262`."*
- *"What are the latest public CRS announcements for UP Diliman?"*

## Repository Layout

```text
UPLinkMCP/
├── core/                 # uplink-core: pure domain types, validation, error codes, and ports (no I/O)
├── mcp-kit/              # uplink-mcp-kit: sole crate pinning rmcp = "=3.15.0"
├── adapters/
│   └── upd-crs/          # uplink-adapter-upd-crs: UP Diliman CRS HTML + RFC 5545 iCal adapter
├── servers/
│   └── uplink-upd/       # uplink-upd: thin UP Diliman STDIO MCP server binary
├── branding/             # Brand tokens, Interlock Chain SVG logo, and favicon
├── docs/                 # Static GitHub Pages API Explorer
├── learning/             # Read-only API research notes for all 9 UP campuses
├── specs/                # Flat architecture and contract specs (index: specs/AGENTS.md)
├── scripts/              # Purity/boundary guard, spec hygiene, lockfile, and Pages build scripts
├── .cursor/              # Agent rules and task playbooks
└── .github/              # CI, security audit/CodeQL, and GitHub Pages workflows
```

## Development

```bash
make hooks   # install pre-commit rustfmt hook (once per clone)
make check   # lock + fmt-check + build + test + clippy -D warnings + purity + specs
make pages   # assemble static GitHub Pages bundle in dist/pages/
```

See [`AGENTS.md`](AGENTS.md), [`specs/AGENTS.md`](specs/AGENTS.md), and [`specs/campus-mcp-architecture.md`](specs/campus-mcp-architecture.md) for architecture rules, error-code contracts, and contributor workflow.

## License

[MIT](LICENSE) © 2026 jeylordjuls
