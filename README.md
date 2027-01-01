<p align="center">
  <img src="branding/logo.svg" alt="UPLink" width="96" height="96" />
</p>

<h1 align="center">UPLink</h1>

<p align="center">
  Connect AI assistants securely to University of the Philippines academic workflows, schedules, and student services.<br/>
  Built as a collection of Rust-based <strong>Model Context Protocol (MCP)</strong> servers.
</p>

---

## Overview

**UPLink** (repository `UPLinkMCP`) provides safe, read-first MCP integrations for UP campuses using a strict hexagonal Rust architecture. Before writing adapters and servers, this repo catalogs the real HTTP and REST APIs exposed by UP campus systems in [`learning/`](learning/) and makes them browsable via the static API Explorer in [`docs/`](docs/).

> [!NOTE]
> Unofficial community project — not affiliated with or endorsed by the University of the Philippines. Research notes come from read-only inspection of public web pages and public frontend bundles; no credentials, session cookies, or student PII are stored in this repository.

## Campus Research Summary

| Campus | System | Backend / API Style | Notes |
|---|---|---|---|
| **UP Diliman** | UP CRS (`crs.upd.edu.ph`) | HTML + iCal/TXT/PDF/XLSX | Zero-auth public schedules, catalog, and `.ics` calendar ([notes](learning/up-diliman/apis.md)) |
| **UP Los Baños** | UPLB AMIS v5.5.6 | JSON REST API | `api-amis.uplb.edu.ph/api` ([notes](learning/up-los-banos/apis.md)) |
| **UP Baguio** | UPB AMIS | JSON REST API | `api.amis.upb.edu.ph/api` ([notes](learning/up-baguio/apis.md)) |
| **UP Cebu** | UP Cebu AMIS v2.1.1 | JSON REST API | `api-amis.upcebu.edu.ph/api` ([notes](learning/up-cebu/apis.md)) |
| **UP Tacloban** | AMIS v2 + Moodle | JSON REST + Moodle WS | `401` JSON API (`/student/*`) + active Moodle WS ([notes](learning/up-tacloban/apis.md)) |
| **UP Visayas** | UPV CRSIS + WP REST | JSP + WP/Events REST | CRSIS portal + 218-route WP/Events API ([notes](learning/up-visayas/apis.md)) |
| **UP Manila** | OUR Drupal 11 + WP REST | Drupal 11 + WP REST | Public OUR pages + 654-route WP API; SAIS unreachable ([notes](learning/up-manila/apis.md)) |
| **UP Open University** | MyPortal + Registrar | Moodle WS + WP REST | Active Moodle WS + 190-route WP API ([notes](learning/up-open-university/apis.md)) |
| **UP Mindanao** | UPMin WP + Portal | WP/Events REST + Portal | 337-route WP/Events API; Cloudflare-gated portal ([notes](learning/up-mindanao/apis.md)) |

Four campuses (**UPLB, UP Baguio, UP Cebu, UP Tacloban**) share the **AMIS** platform, meaning one parameterized adapter can serve all four. **UP Diliman CRS** exposes deterministic public schedules, catalogs, and RFC 5545 `.ics` calendars with zero auth.

## Repository Layout

```text
UPLinkMCP/
├── core/         # uplink-core: pure domain types, rules, and port traits (no I/O)
├── branding/     # Brand tokens, Interlock Chain SVG logo, and favicon
├── docs/         # Static GitHub Pages API Explorer (zero build deps)
├── learning/     # Read-only API research notes for all 9 UP campuses
├── specs/        # Flat architecture and convention specs (index: specs/AGENTS.md)
├── scripts/      # Domain purity, spec hygiene, lockfile, and Pages build scripts
├── .cursor/      # Agent rules and task playbooks
└── .github/      # CI, security audit/CodeQL, and GitHub Pages workflows
```

Planned crates: `mcp-kit/` (shared `rmcp` harness), `adapters/<system>/` (outbound HTTP/storage clients), and `servers/<name>/` (runnable MCP server binaries).

## Development

Requires the pinned Rust toolchain in `rust-toolchain.toml` (`1.100.1`, with `rustfmt` and `clippy`).

```bash
make hooks   # install pre-commit rustfmt hook (once per clone)
make check   # lock + fmt-check + build + test + clippy -D warnings + purity + specs
make pages   # assemble static GitHub Pages bundle in dist/pages/
```

See [`AGENTS.md`](AGENTS.md) and [`specs/AGENTS.md`](specs/AGENTS.md) for architecture rules, naming conventions, and contributor workflow.

## License

[MIT](LICENSE) © 2026 jeylordjuls
