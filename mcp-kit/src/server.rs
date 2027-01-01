//! `rmcp` `ServerHandler` implementation and STDIO transport entry point.

use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorCode,
    Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
    Tool,
};
use rmcp::service::{RequestContext, RoleServer, ServiceExt};
use rmcp::transport::io::stdio;
use rmcp::{ErrorData as McpError, ServerHandler};
use serde_json::Value;
use thiserror::Error;
use uplink_core::domain::PortError;

use crate::backend::{McpBackend, ServerOptions};
use crate::tools::ToolSpec;

#[derive(Debug, Error)]
pub enum ServeError {
    #[error("MCP initialize failed: {0}")]
    Initialize(String),
    #[error("MCP server task failed: {0}")]
    Join(String),
}

/// Reusable MCP server wrapper enforcing `read_only` policy and error envelopes.
#[derive(Clone)]
pub struct UplinkMcpServer<B> {
    backend: Arc<B>,
    specs: Arc<Vec<ToolSpec>>,
    options: Arc<ServerOptions>,
}

impl<B: McpBackend> UplinkMcpServer<B> {
    pub fn new(backend: Arc<B>, specs: Vec<ToolSpec>, options: ServerOptions) -> Self {
        Self {
            backend,
            specs: Arc::new(specs),
            options: Arc::new(options),
        }
    }

    pub fn enabled_tools(&self) -> Vec<Tool> {
        self.specs
            .iter()
            .filter(|s| s.enabled_for(&self.options))
            .map(ToolSpec::to_rmcp)
            .collect()
    }

    fn find_spec(&self, name: &str) -> Option<&ToolSpec> {
        self.specs.iter().find(|s| s.name == name)
    }

    pub async fn dispatch_call(
        &self,
        name: &str,
        arguments: Value,
    ) -> Result<CallToolResponse, McpError> {
        let Some(spec) = self.find_spec(name) else {
            return Err(McpError::new(
                ErrorCode::METHOD_NOT_FOUND,
                format!("unknown tool `{name}`"),
                None,
            ));
        };
        if !spec.enabled_for(&self.options) {
            return Ok(error_response(PortError::BlockedReadOnly {
                tool: name.to_string(),
            }));
        }

        match self.backend.call_tool(name, arguments).await {
            Ok(value) => {
                let text =
                    serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
                Ok(CallToolResult::success(vec![ContentBlock::text(text)]).into())
            }
            Err(err) => {
                // Log causal detail once at the outermost MCP boundary (stderr only).
                tracing::warn!(tool = name, code = err.code(), error = %err, "tool call failed");
                Ok(error_response(err))
            }
        }
    }
}

fn error_response(err: PortError) -> CallToolResponse {
    let envelope = err.to_envelope();
    let text = serde_json::to_string_pretty(&envelope)
        .unwrap_or_else(|_| format!("{{\"code\":\"{}\"}}", envelope.code));
    CallToolResult::error(vec![ContentBlock::text(text)]).into()
}

impl<B: McpBackend> ServerHandler for UplinkMcpServer<B> {
    fn get_info(&self) -> ServerConfig {
        let mut config = ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(self.options.instructions.clone());
        config.server_info = Implementation::new(
            self.options.server_name.clone(),
            self.options.server_version.clone(),
        );
        config
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(self.enabled_tools()))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.find_spec(name)
            .filter(|s| s.enabled_for(&self.options))
            .map(ToolSpec::to_rmcp)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let args = request
            .arguments
            .map(Value::Object)
            .unwrap_or_else(|| Value::Object(Default::default()));
        self.dispatch_call(&request.name, args).await
    }
}

/// Serve `backend` over stdin/stdout until the client closes stdin.
///
/// Logs go exclusively to `stderr`; `stdout` must stay reserved for MCP JSON-RPC.
pub async fn serve_stdio<B: McpBackend>(
    backend: Arc<B>,
    specs: Vec<ToolSpec>,
    options: ServerOptions,
) -> Result<(), ServeError> {
    tracing::info!(
        server = %options.server_name,
        read_only = options.read_only,
        "starting UPLink stdio MCP server"
    );
    let server = UplinkMcpServer::new(backend, specs, options);
    let running = server
        .serve(stdio())
        .await
        .map_err(|e| ServeError::Initialize(e.to_string()))?;
    running
        .waiting()
        .await
        .map_err(|e| ServeError::Join(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::ToolFuture;
    use serde_json::json;

    struct FakeBackend;

    impl McpBackend for FakeBackend {
        fn call_tool<'a>(
            &'a self,
            name: &'a str,
            _arguments: Value,
        ) -> ToolFuture<'a, Result<Value, PortError>> {
            Box::pin(async move {
                match name {
                    "read_ok" => Ok(json!({ "ok": true })),
                    "fail_drift" => Err(PortError::SchemaDrift {
                        detail: "private-stack-detail".into(),
                    }),
                    _ => Ok(json!({ "mutated": true })),
                }
            })
        }
    }

    fn sample_specs() -> Vec<ToolSpec> {
        vec![
            ToolSpec {
                name: "read_ok",
                description: "Read-only tool",
                read_only: true,
                destructive: false,
                idempotent: true,
                open_world: true,
                input_schema: || json!({ "type": "object" }),
            },
            ToolSpec {
                name: "write_item",
                description: "Mutating tool",
                read_only: false,
                destructive: true,
                idempotent: false,
                open_world: true,
                input_schema: || json!({ "type": "object" }),
            },
            ToolSpec {
                name: "fail_drift",
                description: "Returns schema drift",
                read_only: true,
                destructive: false,
                idempotent: true,
                open_world: true,
                input_schema: || json!({ "type": "object" }),
            },
        ]
    }

    fn opts(read_only: bool) -> ServerOptions {
        ServerOptions {
            server_name: "uplink-test".into(),
            server_version: "0.1.0".into(),
            instructions: "test".into(),
            read_only,
        }
    }

    #[tokio::test]
    async fn read_only_filters_list_and_blocks_direct_dispatch() {
        let srv = UplinkMcpServer::new(Arc::new(FakeBackend), sample_specs(), opts(true));
        let names: Vec<_> = srv.enabled_tools().into_iter().map(|t| t.name).collect();
        assert_eq!(names, vec!["read_ok", "fail_drift"]);

        let blocked = srv.dispatch_call("write_item", json!({})).await.unwrap();
        let text = format!("{blocked:?}");
        assert!(text.contains("UPLINK_TOOL_BLOCKED_READ_ONLY"));
    }

    #[tokio::test]
    async fn unknown_tool_returns_method_not_found() {
        let srv = UplinkMcpServer::new(Arc::new(FakeBackend), sample_specs(), opts(false));
        let err = srv.dispatch_call("nope", json!({})).await.unwrap_err();
        assert_eq!(err.code, ErrorCode::METHOD_NOT_FOUND);
    }

    #[tokio::test]
    async fn schema_drift_returns_safe_envelope() {
        let srv = UplinkMcpServer::new(Arc::new(FakeBackend), sample_specs(), opts(true));
        let res = srv.dispatch_call("fail_drift", json!({})).await.unwrap();
        let text = format!("{res:?}");
        assert!(text.contains("UPLINK_UPSTREAM_SCHEMA_DRIFT"));
        assert!(!text.contains("private-stack-detail"));
    }
}
