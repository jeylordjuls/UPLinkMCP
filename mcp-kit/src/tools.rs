//! Declarative tool specifications and `read_only` gating.

use std::sync::Arc;

use rmcp::model::{JsonObject, Tool, ToolAnnotations};
use serde_json::Value;

use crate::backend::ServerOptions;

/// Static definition of one unprefixed MCP tool exposed by a campus server.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub read_only: bool,
    pub destructive: bool,
    pub idempotent: bool,
    pub open_world: bool,
    pub input_schema: fn() -> Value,
}

impl ToolSpec {
    pub fn to_rmcp(&self) -> Tool {
        let schema = match (self.input_schema)() {
            Value::Object(map) => Arc::new(map),
            _ => Arc::new(JsonObject::new()),
        };
        let annotations = ToolAnnotations::new()
            .read_only(self.read_only)
            .destructive(self.destructive)
            .idempotent(self.idempotent)
            .open_world(self.open_world);
        Tool::new(self.name, self.description, schema).with_annotations(annotations)
    }

    pub fn enabled_for(&self, opts: &ServerOptions) -> bool {
        !(opts.read_only && !self.read_only)
    }
}
