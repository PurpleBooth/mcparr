//! Error types raised by the `mcparr-auth` crate.

use miette::Diagnostic;
use thiserror::Error;

/// Errors raised while validating `JWT` bearer tokens.
#[derive(Debug, Error, Diagnostic)]
pub enum AuthError {
    /// No bearer token was provided in the request.
    #[error("no bearer token provided")]
    #[diagnostic(
        code(mcparr::auth::missing_token),
        help("set the _meta.authorization field in the initialize request to 'Bearer <token>'")
    )]
    MissingToken,

    /// The token was malformed (not a valid `JWT`).
    #[error("invalid token format: {0}")]
    #[diagnostic(
        code(mcparr::auth::invalid_format),
        help("ensure the token is a well-formed JWT with three dot-separated base64 segments")
    )]
    InvalidFormat(String),

    /// The token signature could not be verified.
    #[error("token signature verification failed: {0}")]
    #[diagnostic(
        code(mcparr::auth::invalid_signature),
        help(
            "the token may be signed by a different key than the JWKS endpoint provides, or the JWKS URL is incorrect"
        )
    )]
    InvalidSignature(String),

    /// The token has expired.
    #[error("token has expired")]
    #[diagnostic(
        code(mcparr::auth::expired),
        help("obtain a fresh token from the identity provider")
    )]
    Expired,

    /// The token's `iss` claim does not match the expected issuer.
    #[error("token issuer mismatch: expected {expected}, got {actual}")]
    #[diagnostic(
        code(mcparr::auth::issuer_mismatch),
        help("verify the --jwt-issuer flag matches your identity provider's issuer URL")
    )]
    IssuerMismatch {
        /// The expected issuer `URL`.
        expected: String,
        /// The issuer found in the token's `iss` claim.
        actual: String,
    },

    /// The token's `aud` claim does not include the expected audience.
    #[error("token audience mismatch: expected {expected}")]
    #[diagnostic(
        code(mcparr::auth::audience_mismatch),
        help(
            "verify the --jwt-audience flag matches the audience configured in your identity provider"
        )
    )]
    AudienceMismatch {
        /// The expected audience value.
        expected: String,
    },

    /// The `JWKS` endpoint could not be reached.
    #[error("failed to fetch JWKS from {url}: {err}")]
    #[diagnostic(
        code(mcparr::auth::jwks_fetch),
        help("check that the JWKS URL is reachable and the identity provider is running")
    )]
    JwksFetch {
        /// The `JWKS` endpoint `URL`.
        url: String,
        /// The transport error.
        err: String,
    },

    /// The signing key was not found in the `JWKS`.
    #[error("signing key '{kid}' not found in JWKS")]
    #[diagnostic(
        code(mcparr::auth::key_not_found),
        help(
            "the identity provider may have rotated its keys; the JWKS cache will refresh automatically"
        )
    )]
    KeyNotFound {
        /// The key ID (`kid`) from the token header.
        kid: String,
    },

    /// The required authentication header was not supplied.
    #[error("missing required authentication header: {name}")]
    #[diagnostic(
        code(mcparr::auth::missing_header),
        help("supply the '{name}' header (or the equivalent _meta field) with a valid token")
    )]
    MissingHeader {
        /// The expected header name.
        name: String,
    },

    /// The supplied token did not match the expected value.
    #[error("supplied token does not match the expected value")]
    #[diagnostic(
        code(mcparr::auth::token_mismatch),
        help("verify the token value matches the server's configured token")
    )]
    TokenMismatch,

    /// `RSA` key generation failed during `JWT` issuer construction.
    #[error("RSA key generation failed: {0}")]
    #[diagnostic(
        code(mcparr::auth::key_generation_failed),
        help("this is likely a system-level issue; ensure the entropy source is available")
    )]
    KeyGenerationFailed(String),
}
