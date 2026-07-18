//! Shared parsed-argument type for `mcparr` service binaries.
//!
//! The argument *schema* (field names, help text, defaults, env-var prefixes)
//! is declared declaratively via `#[derive(clap::Args)]` in [`crate::cli_derive`].
//! This module holds only the runtime [`ServiceArgs`] struct that the derived
//! parser maps into and that [`crate::run_service`] consumes.

/// Parsed command-line arguments shared by all `mcparr` service binaries.
///
/// For `AuthType::ApiKey` services, `credential1` holds the API key and
/// `credential2` is unused. For `AuthType::UsernamePassword` services,
/// `credential1` is the username and `credential2` is the password.
#[derive(Debug)]
pub struct ServiceArgs {
    /// Base URL of the upstream instance.
    pub url: String,
    /// Primary credential: API key (for `ApiKey` auth) or username (for
    /// `UsernamePassword` auth).
    pub credential1: String,
    /// Secondary credential: password (for `UsernamePassword` auth).
    /// Unused for `ApiKey` auth.
    pub credential2: String,
    /// Access mode: `full`, `media-management`, or `read-only`.
    pub mode: String,
    /// `OAuth2` token endpoint URL for upstreams behind an auth proxy.
    pub oauth_token_url: Option<String>,
    /// `OAuth2` client ID.
    pub oauth_client_id: Option<String>,
    /// `OAuth2` client secret.
    pub oauth_client_secret: Option<String>,
    /// Optional space-delimited `OAuth2` scope string.
    pub oauth_scope: Option<String>,
    /// `OIDC` `JWKS` endpoint URL for client token validation.
    pub jwks_url: Option<String>,
    /// Expected `JWT` issuer (`iss` claim).
    pub jwt_issuer: Option<String>,
    /// Expected `JWT` audience (`aud` claim).
    pub jwt_audience: Option<String>,
    /// Transport: `stdio`, `http`, or `https`.
    pub transport: String,
    /// Bind address for `HTTP`/`HTTPS` transport.
    pub bind: Option<String>,
    /// Path to the `TLS` certificate file (`PEM`).
    pub tls_cert: Option<String>,
    /// Path to the `TLS` private key file (`PEM`).
    pub tls_key: Option<String>,
    /// Static-token auth: header name the caller must supply.
    pub mcp_token_header: Option<String>,
    /// Static-token auth: the expected token value.
    pub mcp_token_value: Option<String>,
    /// Whether the built-in `OAuth2` `JWT` issuer is enabled.
    pub oauth_issuer: bool,
    /// Client ID expected by the built-in `OAuth2` issuer.
    pub oauth_issuer_client_id: Option<String>,
    /// Client secret expected by the built-in `OAuth2` issuer.
    pub oauth_issuer_client_secret: Option<String>,
}
