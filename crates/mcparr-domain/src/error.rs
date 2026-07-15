//! Domain-level error types for `mcparr`.
//!
//! These errors represent business-rule violations and data-integrity
//! problems that originate in the domain layer, independent of any
//! transport or serialisation concern.

use thiserror::Error;

/// Errors that arise from domain-level validation or conversion.
///
/// These are distinct from infrastructure errors (HTTP failures, parse
/// errors) which live in `mcparr-client`. A domain error means the data
/// violates a business invariant — for example, a torrent progress value
/// outside the valid `0.0..=1.0` range.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DomainError {
    /// A torrent progress value was outside the valid range.
    #[error("torrent progress must be in 0.0..=1.0, got {value}")]
    InvalidProgress { value: f64 },

    /// A required field was missing from the domain object.
    #[error("missing required field: {field}")]
    MissingField { field: String },
}
