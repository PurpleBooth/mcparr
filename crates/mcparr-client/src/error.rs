//! Error type for all `mcparr-client` `HTTP` failures.

use miette::Diagnostic;
use thiserror::Error;

use crate::oauth::OAuthError;

/// Errors returned by the typed `HTTP` clients.
///
/// Every variant a caller might surface to an operator carries a
/// [`miette::Diagnostic`] help message with a concrete suggestion.
#[derive(Debug, Error, Diagnostic)]
pub enum ClientError {
    /// A transport-level `HTTP` failure from `reqwest` (connection refused,
    /// `TLS` handshake failure, timed-out read, etc.).
    #[error("HTTP request failed: {0}")]
    #[diagnostic(
        code(mcparr::client::http),
        help("check that the upstream URL is reachable and the host is running")
    )]
    Http(#[from] reqwest::Error),

    /// A protected endpoint was called on a client that has not authenticated
    /// yet.
    #[error("client is not authenticated")]
    #[diagnostic(
        code(mcparr::client::not_authenticated),
        help("call login() before requesting protected endpoints")
    )]
    NotAuthenticated,

    /// The upstream returned a non-success `HTTP` status.
    #[error("upstream returned status {status}: {body}")]
    #[diagnostic(
        code(mcparr::client::bad_status),
        help("inspect the response body for details, and verify the API key or credentials")
    )]
    BadStatus {
        /// `HTTP` status code returned by the upstream.
        status: u16,
        /// Body text of the upstream response, for diagnostics.
        body: String,
    },

    /// An `OAuth2` token could not be obtained from the authorization server.
    #[error("OAuth2 error: {0}")]
    #[diagnostic(
        code(mcparr::client::oauth),
        help("verify the OAuth2 issuer URL, client ID, and client secret")
    )]
    OAuth(#[from] OAuthError),

    /// A `JSON` deserialisation failure — the upstream returned a response body
    /// that could not be parsed into the expected type.
    #[error("failed to parse upstream response: {0}")]
    #[diagnostic(
        code(mcparr::client::parse),
        help("the upstream may have changed its API contract; check for version mismatches")
    )]
    Parse(#[from] serde_json::Error),

    /// A `URL` could not be constructed safely (invalid base, non-`HTTP`
    /// scheme, or unencodable query parameters).
    #[error("URL construction failed: {0}")]
    #[diagnostic(
        code(mcparr::client::url),
        help("verify the base URL is a valid http:// or https:// address")
    )]
    Url(#[from] crate::url_builder::UrlBuildError),
}
