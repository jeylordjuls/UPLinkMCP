//! Strong validated input types ("parse, don't validate").

use crate::domain::error::PortError;

const MAX_QUERY_LEN: usize = 64;
pub const DEFAULT_NOTICE_LIMIT: usize = 10;
pub const MAX_NOTICE_LIMIT: usize = 50;

/// Six-digit academic term identifier (e.g. `120262` = 2nd Sem AY 2026-2027).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TermId(String);

impl TermId {
    pub fn parse(raw: &str) -> Result<Self, PortError> {
        let trimmed = raw.trim();
        if trimmed.len() != 6 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
            return Err(PortError::InvalidTerm {
                message: format!(
                    "term_id must be a 6-digit academic term code (e.g. `120262`), got `{trimmed}`"
                ),
            });
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Validated course prefix or number (e.g. `CS`, `CS 11`, `Math 11`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CourseQuery(String);

impl CourseQuery {
    /// Strict validation matching CRS schedule query rules: `[A-Za-z0-9. ]+`.
    pub fn parse_schedule(raw: &str) -> Result<Self, PortError> {
        Self::parse_with(raw, false)
    }

    /// Validation matching CRS catalog query rules: `[A-Za-z0-9. -]+`.
    pub fn parse_catalog(raw: &str) -> Result<Self, PortError> {
        Self::parse_with(raw, true)
    }

    fn parse_with(raw: &str, allow_hyphen: bool) -> Result<Self, PortError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(PortError::InvalidQuery {
                message: "query must not be empty (e.g. `CS`, `CS 11`, `Math 11`)".into(),
            });
        }
        if trimmed.len() > MAX_QUERY_LEN {
            return Err(PortError::InvalidQuery {
                message: format!("query must be at most {MAX_QUERY_LEN} characters"),
            });
        }
        let valid = trimmed.bytes().all(|b| {
            b.is_ascii_alphanumeric() || b == b' ' || b == b'.' || (allow_hyphen && b == b'-')
        });
        if !valid {
            return Err(PortError::InvalidQuery {
                message: if allow_hyphen {
                    "query may contain only letters, numbers, spaces, dots, and hyphens".into()
                } else {
                    "query may contain only letters, numbers, spaces, and dots".into()
                },
            });
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Bounded limit for public announcement queries (`1..=50`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoticeLimit(usize);

impl NoticeLimit {
    pub fn parse(raw: Option<u64>) -> Result<Self, PortError> {
        let value = match raw {
            None => DEFAULT_NOTICE_LIMIT,
            Some(n) if (1..=MAX_NOTICE_LIMIT as u64).contains(&n) => n as usize,
            Some(n) => {
                return Err(PortError::LimitOutOfRange {
                    message: format!("limit must be between 1 and {MAX_NOTICE_LIMIT}, got {n}"),
                });
            }
        };
        Ok(Self(value))
    }

    pub fn get(self) -> usize {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn term_id_accepts_six_ascii_digits_only() {
        assert_eq!(TermId::parse("120262").unwrap().as_str(), "120262");
        assert_eq!(TermId::parse(" 120261 ").unwrap().as_str(), "120261");
        for bad in ["", "12026", "1202621", "12026a", "../../x"] {
            assert_eq!(
                TermId::parse(bad).unwrap_err().code(),
                "UPLINK_TERM_INVALID",
                "expected invalid term for {bad:?}"
            );
        }
    }

    #[test]
    fn course_query_enforces_character_rules() {
        assert_eq!(
            CourseQuery::parse_schedule(" CS 11 ").unwrap().as_str(),
            "CS 11"
        );
        assert_eq!(
            CourseQuery::parse_schedule("Stat 1.1").unwrap().as_str(),
            "Stat 1.1"
        );
        assert_eq!(
            CourseQuery::parse_schedule("CS-11").unwrap_err().code(),
            "UPLINK_QUERY_INVALID_SYNTAX"
        );
        assert_eq!(
            CourseQuery::parse_catalog("CS-11").unwrap().as_str(),
            "CS-11"
        );
        for bad in ["", "   ", "CS/11", "CS;drop", &"A".repeat(65)] {
            assert_eq!(
                CourseQuery::parse_catalog(bad).unwrap_err().code(),
                "UPLINK_QUERY_INVALID_SYNTAX",
                "expected invalid query for {bad:?}"
            );
        }
    }

    #[test]
    fn notice_limit_bounds_values() {
        assert_eq!(
            NoticeLimit::parse(None).unwrap().get(),
            DEFAULT_NOTICE_LIMIT
        );
        assert_eq!(NoticeLimit::parse(Some(1)).unwrap().get(), 1);
        assert_eq!(NoticeLimit::parse(Some(50)).unwrap().get(), 50);
        assert_eq!(
            NoticeLimit::parse(Some(0)).unwrap_err().code(),
            "UPLINK_LIMIT_OUT_OF_RANGE"
        );
        assert_eq!(
            NoticeLimit::parse(Some(51)).unwrap_err().code(),
            "UPLINK_LIMIT_OUT_OF_RANGE"
        );
    }
}
