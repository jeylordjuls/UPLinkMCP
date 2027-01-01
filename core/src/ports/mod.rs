//! Core-owned outbound port traits implemented by platform adapters.
//!
//! Uses boxed futures instead of `async-trait` or `tokio` so `uplink-core`
//! stays free of async runtime and proc-macro dependencies.

use std::future::Future;
use std::pin::Pin;

use crate::domain::{
    AcademicEvent, CampusNotice, ClassOffering, CourseQuery, CourseSummary, NoticeLimit, PortError,
    TermId,
};

pub type PortFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait CourseCatalogPort: Send + Sync + 'static {
    fn search_courses<'a>(
        &'a self,
        query: &'a CourseQuery,
    ) -> PortFuture<'a, Result<Vec<CourseSummary>, PortError>>;
}

pub trait SchedulePort: Send + Sync + 'static {
    fn list_classes<'a>(
        &'a self,
        term: &'a TermId,
        query: &'a CourseQuery,
    ) -> PortFuture<'a, Result<Vec<ClassOffering>, PortError>>;
}

pub trait AcademicCalendarPort: Send + Sync + 'static {
    fn list_events<'a>(
        &'a self,
        term: &'a TermId,
    ) -> PortFuture<'a, Result<Vec<AcademicEvent>, PortError>>;
}

pub trait AnnouncementsPort: Send + Sync + 'static {
    fn list_notices<'a>(
        &'a self,
        limit: NoticeLimit,
    ) -> PortFuture<'a, Result<Vec<CampusNotice>, PortError>>;
}
