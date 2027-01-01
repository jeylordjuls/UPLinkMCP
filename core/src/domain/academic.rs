//! Normalized academic domain entities returned across campus adapters.

use serde::{Deserialize, Serialize};

/// One course entry from a campus course catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CourseSummary {
    pub code: String,
    pub title: String,
    pub description: String,
    pub offering_unit: String,
}

/// One scheduled class section offered during a term.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassOffering {
    pub class_code: String,
    pub class_name: String,
    pub credits: String,
    pub schedule_instructor_mode: String,
    pub remarks: String,
    pub enlisting_unit: String,
    pub slots: String,
    pub demand: String,
    pub restrictions: String,
}

/// One academic calendar event (e.g. parsed from an RFC 5545 `.ics` feed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcademicEvent {
    pub uid: String,
    pub summary: String,
    pub description: String,
    pub start: String,
    pub end: String,
    pub categories: Vec<String>,
}

/// One public campus announcement or notice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampusNotice {
    pub title: String,
    pub posted_at: String,
    pub body: String,
}
