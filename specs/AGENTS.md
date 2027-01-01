# Specs routing index

Consult the spec(s) when a condition applies — you MUST read the linked leaf when
the condition matches.

Specs are **flat**: every leaf is `specs/<name>.md`. Do not add subfolders.

## Start here

- **Glossary** — [`glossary.md`](glossary.md)
  - Condition: you are naming a crate, type, field, tool, or config key
  - Signals: naming, terminology, rename, "should this be called"

- **Open decisions** — [`open-decisions.md`](open-decisions.md)
  - Condition: you hit an unresolved question or assume a stack, transport, auth, or API choice
  - Signals: D1–D4, assumption, TBD, "which should we use"

## Architecture

- **Hexagonal architecture** — [`hexagonal-architecture.md`](hexagonal-architecture.md)
  - Condition: change adds a crate dependency or crosses layer boundaries
  - Signals: port, adapter, inbound, outbound, domain, I/O, `uplink-core`, purity

- **Repository layout** — [`repository-layout.md`](repository-layout.md)
  - Condition: adding crates, directories, or changing workspace membership
  - Signals: `Cargo.toml`, workspace, crate, folder structure

- **Campus MCP architecture** — [`campus-mcp-architecture.md`](campus-mcp-architecture.md)
  - Condition: adding or changing a campus binary, platform adapter, error code, or Phase 1 tool contract
  - Signals: `uplink-upd`, `upd-crs`, `servers/`, `adapters/`, `UPLINK_`, `course_search`, `schedule_list`, `calendar_list_events`, `announcements_list`

## MCP

- **MCP conventions** — [`mcp-conventions.md`](mcp-conventions.md)
  - Condition: adding or changing an MCP server, tool schema, transport, error format, or `rmcp` usage
  - Signals: `rmcp`, `mcp-kit`, tool, `read_only`, STDIO, Streamable HTTP, `ToolError`, schema
