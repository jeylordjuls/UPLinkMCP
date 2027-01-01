//! Typed error taxonomy and immutable symbolic error-code contract.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The four architectural error classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    Validation,
    Policy,
    TransientInfra,
    SchemaDrift,
}

/// Safe external error payload returned to MCP clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorEnvelope {
    pub code: &'static str,
    pub message: String,
    pub retryable: bool,
}

/// Typed boundary error produced by domain parsing and outbound adapters.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum PortError {
    #[error("{message}")]
    InvalidQuery { message: String },

    #[error("{message}")]
    InvalidTerm { message: String },

    #[error("{message}")]
    LimitOutOfRange { message: String },

    #[error("tool `{tool}` is disabled in read-only mode")]
    BlockedReadOnly { tool: String },

    #[error("upstream request timed out")]
    UpstreamTimeout,

    #[error("upstream rate limit reached")]
    UpstreamRateLimited,

    #[error("upstream service unavailable (status {status})")]
    UpstreamUnavailable { status: String },

    #[error("upstream response did not match expected format: {detail}")]
    SchemaDrift { detail: String },
}

impl PortError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidQuery { .. } => "UPLINK_QUERY_INVALID_SYNTAX",
            Self::InvalidTerm { .. } => "UPLINK_TERM_INVALID",
            Self::LimitOutOfRange { .. } => "UPLINK_LIMIT_OUT_OF_RANGE",
            Self::BlockedReadOnly { .. } => "UPLINK_TOOL_BLOCKED_READ_ONLY",
            Self::UpstreamTimeout => "UPLINK_UPSTREAM_TIMEOUT",
            Self::UpstreamRateLimited => "UPLINK_UPSTREAM_RATE_LIMITED",
            Self::UpstreamUnavailable { .. } => "UPLINK_UPSTREAM_UNAVAILABLE",
            Self::SchemaDrift { .. } => "UPLINK_UPSTREAM_SCHEMA_DRIFT",
        }
    }

    pub const fn class(&self) -> ErrorClass {
        match self {
            Self::InvalidQuery { .. } | Self::InvalidTerm { .. } | Self::LimitOutOfRange { .. } => {
                ErrorClass::Validation
            }
            Self::BlockedReadOnly { .. } => ErrorClass::Policy,
            Self::UpstreamTimeout
            | Self::UpstreamRateLimited
            | Self::UpstreamUnavailable { .. } => ErrorClass::TransientInfra,
            Self::SchemaDrift { .. } => ErrorClass::SchemaDrift,
        }
    }

    pub const fn retryable(&self) -> bool {
        matches!(self.class(), ErrorClass::TransientInfra)
    }

    /// Safe external message (internal schema details stay in stderr logs).
    pub fn to_envelope(&self) -> ErrorEnvelope {
        let message = match self {
            Self::SchemaDrift { .. } => {
                "upstream returned an unexpected response format".to_string()
            }
            other => other.to_string(),
        };
        ErrorEnvelope {
            code: self.code(),
            message,
            retryable: self.retryable(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_and_retryable_match_contract() {
        let cases = [
            (
                PortError::InvalidQuery {
                    message: "bad".into(),
                },
                "UPLINK_QUERY_INVALID_SYNTAX",
                false,
                ErrorClass::Validation,
            ),
            (
                PortError::InvalidTerm {
                    message: "bad".into(),
                },
                "UPLINK_TERM_INVALID",
                false,
                ErrorClass::Validation,
            ),
            (
                PortError::BlockedReadOnly {
                    tool: "mutate".into(),
                },
                "UPLINK_TOOL_BLOCKED_READ_ONLY",
                false,
                ErrorClass::Policy,
            ),
            (
                PortError::UpstreamTimeout,
                "UPLINK_UPSTREAM_TIMEOUT",
                true,
                ErrorClass::TransientInfra,
            ),
            (
                PortError::UpstreamRateLimited,
                "UPLINK_UPSTREAM_RATE_LIMITED",
                true,
                ErrorClass::TransientInfra,
            ),
            (
                PortError::UpstreamUnavailable {
                    status: "503".into(),
                },
                "UPLINK_UPSTREAM_UNAVAILABLE",
                true,
                ErrorClass::TransientInfra,
            ),
            (
                PortError::SchemaDrift {
                    detail: "internal html dump".into(),
                },
                "UPLINK_UPSTREAM_SCHEMA_DRIFT",
                false,
                ErrorClass::SchemaDrift,
            ),
        ];

        for (err, code, retryable, class) in cases {
            assert_eq!(err.code(), code);
            assert_eq!(err.retryable(), retryable);
            assert_eq!(err.class(), class);
            let env = err.to_envelope();
            assert_eq!(env.code, code);
            assert_eq!(env.retryable, retryable);
        }

        // Internal schema detail must not leak to external envelope.
        let drift = PortError::SchemaDrift {
            detail: "secret-internal-marker".into(),
        };
        assert!(!drift
            .to_envelope()
            .message
            .contains("secret-internal-marker"));
    }
}
