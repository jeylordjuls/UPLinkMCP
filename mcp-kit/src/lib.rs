//! Shared STDIO MCP harness for UPLink campus servers.
//!
//! Built on `rmcp = "=3.15.0"`. Campus servers under `servers/` depend on this
//! crate instead of `rmcp` directly so `read_only` enforcement, error envelopes,
//! and STDIO transport rules live in one place.

pub mod backend;
pub mod server;
pub mod tools;

pub use backend::{McpBackend, ServerOptions, ToolFuture};
pub use server::{serve_stdio, ServeError, UplinkMcpServer};
pub use tools::ToolSpec;
