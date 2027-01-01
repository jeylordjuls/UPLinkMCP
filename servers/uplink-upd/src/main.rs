//! Thin composition root for the UP Diliman STDIO MCP server (`uplink-upd`).
//!
//! Exposes unprefixed read-only tools backed by `uplink-adapter-upd-crs`
//! through `uplink-mcp-kit`. All logs go exclusively to `stderr` so `stdout`
//! remains reserved for MCP JSON-RPC frames.

use std::sync::Arc;

use anyhow::{bail, Result};
use serde_json::{json, Value};
use uplink_adapter_upd_crs::{UpdCrsClient, UpdCrsConfig};
use uplink_core::domain::{CampusId, CourseQuery, NoticeLimit, PortError, TermId};
use uplink_core::ports::{
    AcademicCalendarPort, AnnouncementsPort, CourseCatalogPort, SchedulePort,
};
use uplink_mcp_kit::{serve_stdio, McpBackend, ServerOptions, ToolFuture, ToolSpec};

struct UpdBackend<C> {
    client: C,
}

impl<C> UpdBackend<C>
where
    C: CourseCatalogPort + SchedulePort + AcademicCalendarPort + AnnouncementsPort,
{
    fn new(client: C) -> Self {
        Self { client }
    }
}

impl<C> McpBackend for UpdBackend<C>
where
    C: CourseCatalogPort + SchedulePort + AcademicCalendarPort + AnnouncementsPort,
{
    fn call_tool<'a>(
        &'a self,
        name: &'a str,
        arguments: Value,
    ) -> ToolFuture<'a, Result<Value, PortError>> {
        Box::pin(async move {
            match name {
                "course_search" => {
                    let raw = arguments
                        .get("query")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let query = CourseQuery::parse_catalog(raw)?;
                    let courses = self.client.search_courses(&query).await?;
                    Ok(json!({
                        "campus": CampusId::UpDiliman.slug(),
                        "query": query.as_str(),
                        "count": courses.len(),
                        "courses": courses,
                    }))
                }
                "schedule_list" => {
                    let raw_term = arguments
                        .get("term_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let raw_query = arguments
                        .get("query")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let term = TermId::parse(raw_term)?;
                    let query = CourseQuery::parse_schedule(raw_query)?;
                    let classes = self.client.list_classes(&term, &query).await?;
                    Ok(json!({
                        "campus": CampusId::UpDiliman.slug(),
                        "term_id": term.as_str(),
                        "query": query.as_str(),
                        "count": classes.len(),
                        "classes": classes,
                    }))
                }
                "calendar_list_events" => {
                    let raw_term = arguments
                        .get("term_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let term = TermId::parse(raw_term)?;
                    let events = self.client.list_events(&term).await?;
                    Ok(json!({
                        "campus": CampusId::UpDiliman.slug(),
                        "term_id": term.as_str(),
                        "count": events.len(),
                        "events": events,
                    }))
                }
                "announcements_list" => {
                    let limit = NoticeLimit::parse(arguments.get("limit").and_then(Value::as_u64))?;
                    let notices = self.client.list_notices(limit).await?;
                    Ok(json!({
                        "campus": CampusId::UpDiliman.slug(),
                        "count": notices.len(),
                        "announcements": notices,
                    }))
                }
                other => Err(PortError::InvalidQuery {
                    message: format!("unsupported tool `{other}`"),
                }),
            }
        })
    }
}

fn tool_specs() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "course_search",
            description: "Search UP Diliman CRS course catalog by course prefix or number (e.g. `CS`, `Math 11`).",
            read_only: true,
            destructive: false,
            idempotent: true,
            open_world: true,
            input_schema: || {
                json!({
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Course prefix or number (letters, numbers, spaces, dots, hyphens; max 64 chars)."
                        }
                    },
                    "required": ["query"],
                    "additionalProperties": false
                })
            },
        },
        ToolSpec {
            name: "schedule_list",
            description: "List UP Diliman CRS class offerings for an academic term and course query.",
            read_only: true,
            destructive: false,
            idempotent: true,
            open_world: true,
            input_schema: || {
                json!({
                    "type": "object",
                    "properties": {
                        "term_id": {
                            "type": "string",
                            "description": "6-digit academic term code (e.g. `120262` for 2nd Sem AY 2026-2027)."
                        },
                        "query": {
                            "type": "string",
                            "description": "Course prefix or number (letters, numbers, spaces, dots; max 64 chars)."
                        }
                    },
                    "required": ["term_id", "query"],
                    "additionalProperties": false
                })
            },
        },
        ToolSpec {
            name: "calendar_list_events",
            description: "List UP Diliman academic calendar events from the official CRS iCalendar (.ics) feed.",
            read_only: true,
            destructive: false,
            idempotent: true,
            open_world: true,
            input_schema: || {
                json!({
                    "type": "object",
                    "properties": {
                        "term_id": {
                            "type": "string",
                            "description": "6-digit academic term code (e.g. `120262`)."
                        }
                    },
                    "required": ["term_id"],
                    "additionalProperties": false
                })
            },
        },
        ToolSpec {
            name: "announcements_list",
            description: "List recent public UP Diliman CRS announcements.",
            read_only: true,
            destructive: false,
            idempotent: true,
            open_world: true,
            input_schema: || {
                json!({
                    "type": "object",
                    "properties": {
                        "limit": {
                            "type": "integer",
                            "minimum": 1,
                            "maximum": 50,
                            "description": "Maximum number of announcements to return (default: 10)."
                        }
                    },
                    "additionalProperties": false
                })
            },
        },
    ]
}

struct CliArgs {
    read_only: bool,
    base_url: Option<String>,
}

fn parse_args() -> Result<CliArgs> {
    let mut read_only = false;
    let mut base_url = None;
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--read-only" => read_only = true,
            "--base-url" => {
                let value = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--base-url requires a URL argument"))?;
                base_url = Some(value);
            }
            "--help" | "-h" => {
                eprintln!("uplink-upd [--read-only] [--base-url <url>]");
                std::process::exit(0);
            }
            other => bail!("unknown argument: {other}"),
        }
    }

    Ok(CliArgs {
        read_only,
        base_url,
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = parse_args()?;
    let mut cfg = UpdCrsConfig::default();
    if let Some(url) = cli.base_url {
        cfg.base_url = url;
    }

    let client = UpdCrsClient::new(cfg)?;
    let backend = Arc::new(UpdBackend::new(client));
    let options = ServerOptions {
        server_name: "uplink-upd".to_string(),
        server_version: env!("CARGO_PKG_VERSION").to_string(),
        instructions: format!(
            "Read-only MCP server for {} CRS (public schedules, course catalog, academic calendar, and announcements).",
            CampusId::UpDiliman.display_name()
        ),
        read_only: cli.read_only,
    };

    serve_stdio(backend, tool_specs(), options).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uplink_core::domain::{AcademicEvent, CampusNotice, ClassOffering, CourseSummary};
    use uplink_core::ports::PortFuture;
    use uplink_mcp_kit::UplinkMcpServer;

    struct FakeCrs;

    impl CourseCatalogPort for FakeCrs {
        fn search_courses<'a>(
            &'a self,
            _query: &'a CourseQuery,
        ) -> PortFuture<'a, Result<Vec<CourseSummary>, PortError>> {
            Box::pin(async {
                Ok(vec![CourseSummary {
                    code: "CS 11".into(),
                    title: "Computer Programming I".into(),
                    description: "Intro".into(),
                    offering_unit: "DCS".into(),
                }])
            })
        }
    }

    impl SchedulePort for FakeCrs {
        fn list_classes<'a>(
            &'a self,
            _term: &'a TermId,
            _query: &'a CourseQuery,
        ) -> PortFuture<'a, Result<Vec<ClassOffering>, PortError>> {
            Box::pin(async { Ok(vec![]) })
        }
    }

    impl AcademicCalendarPort for FakeCrs {
        fn list_events<'a>(
            &'a self,
            _term: &'a TermId,
        ) -> PortFuture<'a, Result<Vec<AcademicEvent>, PortError>> {
            Box::pin(async { Ok(vec![]) })
        }
    }

    impl AnnouncementsPort for FakeCrs {
        fn list_notices<'a>(
            &'a self,
            _limit: NoticeLimit,
        ) -> PortFuture<'a, Result<Vec<CampusNotice>, PortError>> {
            Box::pin(async { Ok(vec![]) })
        }
    }

    #[tokio::test]
    async fn server_exposes_unprefixed_tools_and_validates_inputs() {
        let srv = UplinkMcpServer::new(
            Arc::new(UpdBackend::new(FakeCrs)),
            tool_specs(),
            ServerOptions {
                server_name: "uplink-upd".into(),
                server_version: "0.1.0".into(),
                instructions: "test".into(),
                read_only: true,
            },
        );
        let names: Vec<_> = srv.enabled_tools().into_iter().map(|t| t.name).collect();
        assert_eq!(
            names,
            vec![
                "course_search",
                "schedule_list",
                "calendar_list_events",
                "announcements_list"
            ]
        );

        let ok = srv
            .dispatch_call("course_search", json!({ "query": "CS" }))
            .await
            .unwrap();
        assert!(format!("{ok:?}").contains("CS 11"));

        let bad = srv
            .dispatch_call("schedule_list", json!({ "term_id": "bad", "query": "CS" }))
            .await
            .unwrap();
        assert!(format!("{bad:?}").contains("UPLINK_TERM_INVALID"));
    }
}
