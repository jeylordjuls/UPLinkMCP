//! Pure domain types, validation rules, error contracts, and port traits for UPLink.
//!
//! No I/O, async runtime, HTTP, or MCP SDK dependencies are allowed here.
//! See `specs/hexagonal-architecture.md` and `specs/campus-mcp-architecture.md`.

pub mod domain;
pub mod ports;
