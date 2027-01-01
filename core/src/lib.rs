//! Pure domain types, validation rules, and port traits for UPLinkMCP.
//!
//! No I/O, async runtime, HTTP, or MCP SDK dependencies are allowed here.
//! See `specs/hexagonal-architecture.md`.

pub mod domain;
pub mod ports;
