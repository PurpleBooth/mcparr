//! Error types raised by the `mcparr-mock` crate.
//!
//! Failures that can be surfaced to an operator (for example, during `MockServer`
//! construction or while binding the listener) are reported as [`MockServerError`]
//! diagnostics so that callers using `miette` get a structured report.

use miette::Diagnostic;
use thiserror::Error;

/// Errors raised while constructing or running a [`MockServer`](crate::MockServer).
#[derive(Debug, Error, Diagnostic)]
pub enum MockServerError {
    /// The `TCP` listener could not be bound to `127.0.0.1:0`.
    #[error("failed to bind mock server listener: {0}")]
    #[diagnostic(code(mcparr::mock::bind_failed))]
    BindFailed(#[from] std::io::Error),
}
