---
title: Campus MCP Architecture
status: built (phase 1 - uplink-upd)
owner: jeylordjuls
source_anchors:
  - Cargo.toml
  - core/src/
  - mcp-kit/src/
  - adapters/upd-crs/src/
  - servers/uplink-upd/src/main.rs
---

## Summary

UPLink exposes **one thin MCP binary per campus** (`servers/uplink-<campus>/`)
built on shared platform adapters (`adapters/<platform>/`), a single `rmcp`
harness (`mcp-kit/`), and the pure domain + ports crate (`uplink-core`). Tool
names are **unprefixed** (`schedule_list`, `course_search`,
`calendar_list_events`, `announcements_list`) because each MCP server instance
targets exactly one campus.

## Decisions Locked

- **Option C deployment shape**: thin per-campus binaries under `servers/uplink-<campus>/` sharing platform adapters under `adapters/`.
- **Phase 1 vertical slice**: UP Diliman (`servers/uplink-upd/` + `adapters/upd-crs/`), zero-auth read-only tools.
- **Unprefixed tool names**: `<domain>_<action>` without campus prefix.
- **`rmcp` isolation**: pinned exactly (`=3.15.0`) inside `mcp-kit/Cargo.toml` only. Enforced by `scripts/check-domain-purity.sh`.
- **Adapter isolation**: no crate under `adapters/` may depend on a sibling adapter.

## Phase 1 Tool Surface (`uplink-upd`)

| Tool | Input Schema | Port | Read-only |
|---|---|---|---|
| `course_search` | `{ query: string }` | `CourseCatalogPort` | yes |
| `schedule_list` | `{ term_id: string, query: string }` | `SchedulePort` | yes |
| `calendar_list_events` | `{ term_id: string }` | `AcademicCalendarPort` | yes |
| `announcements_list` | `{ limit?: integer (1..=50) }` | `AnnouncementsPort` | yes |

## Error Code Contract

Every `PortError` maps to a structured JSON envelope `{ code, message, retryable }`
inside `CallToolResult::error`, with immutable symbolic codes:

- `UPLINK_QUERY_INVALID_SYNTAX` (validation, non-retryable)
- `UPLINK_TERM_INVALID` (validation, non-retryable)
- `UPLINK_LIMIT_OUT_OF_RANGE` (validation, non-retryable)
- `UPLINK_TOOL_BLOCKED_READ_ONLY` (policy, non-retryable)
- `UPLINK_UPSTREAM_TIMEOUT` (transient infra, retryable)
- `UPLINK_UPSTREAM_RATE_LIMITED` (transient infra, retryable)
- `UPLINK_UPSTREAM_UNAVAILABLE` (transient infra, retryable)
- `UPLINK_UPSTREAM_SCHEMA_DRIFT` (parse/schema mismatch, non-retryable)

## Related specs

- `hexagonal-architecture.md`
- `repository-layout.md`
- `mcp-conventions.md`
- `open-decisions.md`
