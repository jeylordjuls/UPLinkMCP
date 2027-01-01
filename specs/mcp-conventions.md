---
title: MCP Conventions
status: built (phase 1)
owner: jeylordjuls
source_anchors:
  - mcp-kit/src/
  - servers/uplink-upd/src/main.rs
---

## Summary

Baseline contract for all MCP servers in UPLinkMCP so tools behave consistently
for AI clients and fail safely around academic records and credentials.

## Requirements

- **SDK isolation**: `rmcp` is pinned to an exact version inside `mcp-kit/` once created (do not use floating ranges). Server crates depend on `mcp-kit`, not `rmcp` directly.
- **Tool naming**: lowercase `snake_case` as `<domain>_<action>` (for example `schedule_list`, `course_search`). Keep names stable; renaming or changing required schema fields is a breaking change (`!` in Conventional Commits).
- **Read-only safety**: every mutating or side-effectful tool declares itself as mutating so `read_only` mode omits it at registration and rejects direct dispatch.
- **Fail-closed validation**: validate inputs against domain rules in `uplink-core` before invoking adapters; reject invalid or out-of-range inputs with structured `ToolError` messages rather than guessing defaults.
- **No secret or PII leakage**: never include raw credentials, session cookies, tokens, or unnecessary student PII in tool errors, `tracing` logs, or stdout (stdout is reserved for the MCP STDIO protocol stream — all logs go to `stderr`).
- **Transport**: STDIO is the baseline local transport; Streamable HTTP requires explicit auth and decision tracking (see `open-decisions.md` D2).

## Related specs

- `hexagonal-architecture.md`
- `repository-layout.md`
- `open-decisions.md`
