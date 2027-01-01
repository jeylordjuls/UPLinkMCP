//! Host backend trait and server options for `uplink-mcp-kit`.

use std::future::Future;
use std::pin::Pin;

use serde_json::Value;
use uplink_core::domain::PortError;

/// Startup configuration for one campus MCP server instance.
#[derive(Debug, Clone)]
pub struct ServerOptions {
    pub server_name: String,
    pub server_version: String,
    pub instructions: String,
    /// When true, mutating (`!read_only`) tools are omitted from `tools/list`
    /// and rejected at `tools/call` with `UPLINK_TOOL_BLOCKED_READ_ONLY`.
    pub read_only: bool,
}

pub type ToolFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Implemented by each thin campus binary's backend adapter wiring.
pub trait McpBackend: Send + Sync + 'static {
    fn call_tool<'a>(
        &'a self,
        name: &'a str,
        arguments: Value,
    ) -> ToolFuture<'a, Result<Value, PortError>>;
}
