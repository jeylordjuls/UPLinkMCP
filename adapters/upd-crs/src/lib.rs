//! HTTP outbound adapter for UP Diliman CRS (`https://crs.upd.edu.ph`).
//!
//! Enforces per-request timeouts, bounded concurrency, and jittered retries
//! on idempotent transient `GET` failures only.

pub mod parser;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use reqwest::{Client, StatusCode};
use tokio::sync::Semaphore;
use uplink_core::domain::{
    AcademicEvent, CampusNotice, ClassOffering, CourseQuery, CourseSummary, NoticeLimit, PortError,
    TermId,
};
use uplink_core::ports::{
    AcademicCalendarPort, AnnouncementsPort, CourseCatalogPort, PortFuture, SchedulePort,
};

pub const DEFAULT_BASE_URL: &str = "https://crs.upd.edu.ph";

const PATH_SEGMENT_ENCODE: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'/')
    .add(b'%');

#[derive(Debug, Clone)]
pub struct UpdCrsConfig {
    pub base_url: String,
    pub timeout_ms: u64,
    pub connect_timeout_ms: u64,
    pub max_retries: u32,
    pub max_concurrent_requests: usize,
}

impl Default for UpdCrsConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_string(),
            timeout_ms: 10_000,
            connect_timeout_ms: 5_000,
            max_retries: 2,
            max_concurrent_requests: 2,
        }
    }
}

#[derive(Clone)]
pub struct UpdCrsClient {
    http: Client,
    base_url: String,
    max_retries: u32,
    limiter: Arc<Semaphore>,
}

impl UpdCrsClient {
    pub fn new(cfg: UpdCrsConfig) -> Result<Self, reqwest::Error> {
        let http = Client::builder()
            .timeout(Duration::from_millis(cfg.timeout_ms))
            .connect_timeout(Duration::from_millis(cfg.connect_timeout_ms))
            .user_agent("UPLink/0.1 (read-only academic API client)")
            .build()?;
        Ok(Self {
            http,
            base_url: cfg.base_url.trim_end_matches('/').to_string(),
            max_retries: cfg.max_retries,
            limiter: Arc::new(Semaphore::new(cfg.max_concurrent_requests.max(1))),
        })
    }

    async fn get_text(&self, path: &str) -> Result<String, PortError> {
        let url = format!("{}{}", self.base_url, path);
        let mut attempt = 0u32;

        loop {
            let _permit =
                self.limiter
                    .acquire()
                    .await
                    .map_err(|_| PortError::UpstreamUnavailable {
                        status: "semaphore_closed".into(),
                    })?;

            let resp = match self.http.get(&url).send().await {
                Ok(r) => r,
                Err(err) => {
                    drop(_permit);
                    if attempt < self.max_retries && (err.is_timeout() || err.is_connect()) {
                        attempt += 1;
                        tokio::time::sleep(backoff_with_jitter(attempt)).await;
                        continue;
                    }
                    return Err(if err.is_timeout() {
                        PortError::UpstreamTimeout
                    } else {
                        PortError::UpstreamUnavailable {
                            status: "network".into(),
                        }
                    });
                }
            };

            let status = resp.status();
            if status.is_success() {
                return resp.text().await.map_err(|e| PortError::SchemaDrift {
                    detail: format!("failed reading response body: {e}"),
                });
            }

            drop(_permit);
            let retryable_status = matches!(
                status,
                StatusCode::TOO_MANY_REQUESTS
                    | StatusCode::BAD_GATEWAY
                    | StatusCode::SERVICE_UNAVAILABLE
                    | StatusCode::GATEWAY_TIMEOUT
            );
            if retryable_status && attempt < self.max_retries {
                attempt += 1;
                tokio::time::sleep(backoff_with_jitter(attempt)).await;
                continue;
            }
            return Err(match status {
                StatusCode::TOO_MANY_REQUESTS => PortError::UpstreamRateLimited,
                other => PortError::UpstreamUnavailable {
                    status: other.as_u16().to_string(),
                },
            });
        }
    }
}

fn backoff_with_jitter(attempt: u32) -> Duration {
    let base_ms = 120u64.saturating_mul(2u64.saturating_pow(attempt.saturating_sub(1)));
    let jitter_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_millis() as u64 % 80)
        .unwrap_or(0);
    Duration::from_millis(base_ms + jitter_ms)
}

impl CourseCatalogPort for UpdCrsClient {
    fn search_courses<'a>(
        &'a self,
        query: &'a CourseQuery,
    ) -> PortFuture<'a, Result<Vec<CourseSummary>, PortError>> {
        Box::pin(async move {
            let encoded = utf8_percent_encode(query.as_str(), PATH_SEGMENT_ENCODE);
            let html = self
                .get_text(&format!("/course_catalog/index/{encoded}"))
                .await?;
            parser::parse_course_catalog_html(&html)
        })
    }
}

impl SchedulePort for UpdCrsClient {
    fn list_classes<'a>(
        &'a self,
        term: &'a TermId,
        query: &'a CourseQuery,
    ) -> PortFuture<'a, Result<Vec<ClassOffering>, PortError>> {
        Box::pin(async move {
            let encoded = utf8_percent_encode(query.as_str(), PATH_SEGMENT_ENCODE);
            let html = self
                .get_text(&format!("/schedule/{}/{encoded}", term.as_str()))
                .await?;
            parser::parse_schedule_html(&html)
        })
    }
}

impl AcademicCalendarPort for UpdCrsClient {
    fn list_events<'a>(
        &'a self,
        term: &'a TermId,
    ) -> PortFuture<'a, Result<Vec<AcademicEvent>, PortError>> {
        Box::pin(async move {
            let ics = self
                .get_text(&format!(
                    "/acadcal_public/index/iCalendar/{}",
                    term.as_str()
                ))
                .await?;
            parser::parse_icalendar(&ics)
        })
    }
}

impl AnnouncementsPort for UpdCrsClient {
    fn list_notices<'a>(
        &'a self,
        limit: NoticeLimit,
    ) -> PortFuture<'a, Result<Vec<CampusNotice>, PortError>> {
        Box::pin(async move {
            let html = self.get_text("/auth/index/announcements").await?;
            parser::parse_announcements_html(&html, limit)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_stub(
        status: &'static str,
        content_type: &'static str,
        body: &'static str,
    ) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = [0u8; 1024];
                let _ = socket.read(&mut buf).await;
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(resp.as_bytes()).await;
            }
        });
        format!("http://{addr}")
    }

    fn client_for(base_url: String) -> UpdCrsClient {
        UpdCrsClient::new(UpdCrsConfig {
            base_url,
            max_retries: 0,
            ..Default::default()
        })
        .unwrap()
    }

    #[tokio::test]
    async fn contract_fetches_schedule_and_calendar_from_stub() {
        let base = spawn_stub(
            "200 OK",
            "text/html",
            "<table><tr><th>Class Code</th><th>Class</th><th>Credits</th><th>Schedule</th><th>Remarks</th><th>Unit</th><th>Slots</th><th>Demand</th><th>Restrictions</th></tr><tr><td>10001</td><td>CS 11 ABC</td><td>3.0</td><td>MW 1-2PM</td><td></td><td>DCS</td><td>5 / 20</td><td>12</td><td></td></tr></table>",
        )
        .await;
        let client = client_for(base);
        let term = TermId::parse("120262").unwrap();
        let q = CourseQuery::parse_schedule("CS 11").unwrap();
        let rows = client.list_classes(&term, &q).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].class_code, "10001");
    }

    #[tokio::test]
    async fn contract_maps_429_and_503_to_typed_errors() {
        let base_429 = spawn_stub("429 Too Many Requests", "text/plain", "slow down").await;
        let err = client_for(base_429)
            .list_events(&TermId::parse("120262").unwrap())
            .await
            .unwrap_err();
        assert_eq!(err.code(), "UPLINK_UPSTREAM_RATE_LIMITED");
        assert!(err.retryable());

        let base_503 = spawn_stub("503 Service Unavailable", "text/plain", "down").await;
        let err = client_for(base_503)
            .list_events(&TermId::parse("120262").unwrap())
            .await
            .unwrap_err();
        assert_eq!(err.code(), "UPLINK_UPSTREAM_UNAVAILABLE");
        assert!(err.retryable());
    }
}
