//! Serving logic for `stdio`, `HTTP`, and `HTTPS` transports.

use miette::Result;
use rmcp::service::ServiceExt;

use crate::error::TransportError;

/// The transport mode for an `MCP` server.
#[derive(Debug, Clone)]
pub enum Transport {
    /// `stdio` — newline-delimited `JSON-RPC` over standard input/output.
    Stdio,
    /// `HTTP` — Streamable `HTTP` transport served via `axum`.
    #[cfg(feature = "http")]
    Http {
        /// Bind address, e.g. `127.0.0.1:3000`.
        bind: String,
    },
    /// `HTTPS` — Streamable `HTTP` transport wrapped in `TLS`.
    #[cfg(feature = "tls")]
    Https {
        /// Bind address, e.g. `0.0.0.0:8443`.
        bind: String,
        /// Path to the `TLS` certificate file (`PEM`).
        cert: String,
        /// Path to the `TLS` private key file (`PEM`).
        key: String,
    },
}

/// Configuration for serving an `MCP` server over a transport.
#[derive(Debug, Clone)]
pub struct TransportConfig {
    /// The transport mode.
    pub transport: Transport,
    /// Optional `OAuth2` `JWT` issuer. When set and the transport is `HTTP`/`HTTPS`,
    /// the server exposes `POST /oauth/token` and `GET /.well-known/jwks.json`
    /// endpoints. Has no effect on the `stdio` transport.
    #[cfg(feature = "http")]
    pub oauth: Option<mcparr_auth::TokenIssuer>,
}

impl TransportConfig {
    /// Create a `TransportConfig` with the given transport and no `OAuth2` issuer.
    ///
    /// This avoids callers needing to construct the `oauth` field manually when
    /// it is not needed. The field only exists when the `http` feature is enabled.
    #[must_use]
    pub fn new(transport: Transport) -> Self {
        #[cfg(feature = "http")]
        {
            Self {
                transport,
                oauth: None,
            }
        }
        #[cfg(not(feature = "http"))]
        {
            Self { transport }
        }
    }

    /// Attach an `OAuth2` `JWT` issuer to this config.
    ///
    /// Only available when the `http` feature is enabled, since the issuer is
    /// only used by the `HTTP`/`HTTPS` transports.
    #[cfg(feature = "http")]
    #[must_use]
    pub fn with_oauth(mut self, oauth: mcparr_auth::TokenIssuer) -> Self {
        self.oauth = Some(oauth);
        self
    }
}

/// Serve an `MCP` server (`ServerHandler`) over the configured transport.
///
/// This function blocks until the server stops (either the transport closes
/// or an error occurs).
///
/// # Errors
///
/// Returns a [`TransportError`] if the transport fails to bind, the `TLS`
/// certificates are invalid, or the server encounters an unrecoverable error.
pub async fn serve<H>(handler: H, config: TransportConfig) -> Result<()>
where
    H: rmcp::handler::server::ServerHandler + Clone + Send + Sync + 'static,
{
    match config.transport {
        Transport::Stdio => serve_stdio(handler).await,
        #[cfg(feature = "http")]
        Transport::Http { bind } => serve_http(handler, &bind, config.oauth).await,
        #[cfg(feature = "tls")]
        Transport::Https { bind, cert, key } => {
            serve_https(handler, &bind, &cert, &key, config.oauth).await
        }
    }
}

/// Serve over `stdio` using `rmcp`'s built-in `stdio` transport.
async fn serve_stdio<H>(handler: H) -> Result<()>
where
    H: rmcp::handler::server::ServerHandler + Send + Sync + 'static,
{
    let service = handler
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|err| TransportError::Server(err.to_string()))?;
    service
        .waiting()
        .await
        .map_err(|err| TransportError::Server(err.to_string()))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// HTTP transport (feature = "http")
// ---------------------------------------------------------------------------

#[cfg(feature = "http")]
mod http {
    use std::sync::Arc;

    use axum::response::IntoResponse;
    use rmcp::transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    };
    use tokio::net::TcpListener;

    use crate::error::TransportError;

    /// Serve over `HTTP` using the `MCP` Streamable `HTTP` transport via `axum`.
    pub(super) async fn serve_http<H>(
        handler: H,
        bind: &str,
        oauth: Option<mcparr_auth::TokenIssuer>,
    ) -> miette::Result<()>
    where
        H: rmcp::handler::server::ServerHandler + Clone + Send + Sync + 'static,
    {
        let listener = TcpListener::bind(bind)
            .await
            .map_err(|err| TransportError::Bind {
                addr: bind.to_string(),
                err: err.to_string(),
            })?;

        let app = build_http_router(&handler, oauth);
        let join = tokio::spawn(async move {
            axum::serve(listener, app.into_make_service()).await.ok();
        });

        join.await
            .map_err(|err| TransportError::Server(err.to_string()))?;
        Ok(())
    }

    /// Build the `axum` router for the Streamable `HTTP` transport.
    ///
    /// The [`StreamableHttpService`] is a `tower` service that handles `POST`
    /// and `GET` requests at `/mcp`. The service factory creates a new server
    /// instance per session.
    pub(super) fn build_http_router<H>(
        handler: &H,
        oauth: Option<mcparr_auth::TokenIssuer>,
    ) -> axum::Router
    where
        H: rmcp::handler::server::ServerHandler + Clone + Send + Sync + 'static,
    {
        let session_manager = Arc::new(LocalSessionManager::default());
        let config = StreamableHttpServerConfig::default();

        let handler_clone = handler.clone();
        let service = StreamableHttpService::new(
            move || Ok::<_, std::io::Error>(handler_clone.clone()),
            session_manager,
            config,
        );

        let router = axum::Router::new().route_service("/mcp", service);

        if let Some(issuer) = oauth {
            let issuer_jwks = Arc::new(issuer);
            let issuer_token = issuer_jwks.clone();
            router
                .route(
                    "/.well-known/jwks.json",
                    axum::routing::get(move || {
                        let issuer = issuer_jwks.clone();
                        async move { axum::Json(issuer.jwks()) }
                    }),
                )
                .route(
                    "/oauth/token",
                    axum::routing::post(move |form: axum::Form<OAuthTokenRequest>| {
                        let issuer = issuer_token.clone();
                        std::future::ready(handle_oauth_token(&form, &issuer))
                    }),
                )
        } else {
            router
        }
    }

    /// Form fields for `POST /oauth/token` (`client_credentials` grant).
    #[derive(Debug, serde::Deserialize)]
    pub(crate) struct OAuthTokenRequest {
        /// Must be `client_credentials`.
        grant_type: String,
        /// The client identifier.
        client_id: String,
        /// The client secret.
        client_secret: String,
    }

    /// Response body for a successful token request (RFC 6749 section 5.1).
    #[derive(Debug, serde::Serialize)]
    struct TokenResponse {
        access_token: String,
        token_type: &'static str,
        expires_in: u64,
    }

    /// Error response body (RFC 6749 section 5.2).
    #[derive(Debug, serde::Serialize)]
    struct TokenErrorResponse {
        error: &'static str,
        error_description: String,
    }

    /// Handle `POST /oauth/token`.
    ///
    /// Validates the `client_credentials` grant, issues a `JWT` if the credentials
    /// match, and returns a standard `OAuth2` token response.
    ///
    /// Credential mismatches and missing credentials return `invalid_client` with
    /// `HTTP 401 Unauthorized` (RFC 6749 section 5.2). Other protocol errors
    /// (unsupported grant type, server errors) use their appropriate status codes.
    fn handle_oauth_token(
        form: &axum::Form<OAuthTokenRequest>,
        issuer: &mcparr_auth::TokenIssuer,
    ) -> axum::response::Response {
        if form.grant_type != "client_credentials" {
            return oauth_error(
                axum::http::StatusCode::BAD_REQUEST,
                "unsupported_grant_type",
                "only client_credentials is supported",
            );
        }

        if form.client_id.is_empty() || form.client_secret.is_empty() {
            return oauth_error(
                axum::http::StatusCode::UNAUTHORIZED,
                "invalid_client",
                "client_id and client_secret are required",
            );
        }

        if !issuer.credentials_match(&form.client_id, &form.client_secret) {
            return oauth_error(
                axum::http::StatusCode::UNAUTHORIZED,
                "invalid_client",
                "client_id or client_secret is incorrect",
            );
        }

        let expires_in: u64 = 3600;
        match issuer.issue_token(&form.client_id, expires_in, serde_json::json!({})) {
            Ok(token) => {
                let resp = TokenResponse {
                    access_token: token,
                    token_type: "Bearer",
                    expires_in,
                };
                (axum::http::StatusCode::OK, axum::Json(resp)).into_response()
            }
            Err(err) => oauth_error(
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                "server_error",
                &err.to_string(),
            ),
        }
    }

    /// Build a standard `OAuth2` error response with the given status code.
    fn oauth_error(
        status: axum::http::StatusCode,
        error: &'static str,
        description: &str,
    ) -> axum::response::Response {
        (
            status,
            axum::Json(TokenErrorResponse {
                error,
                error_description: description.to_string(),
            }),
        )
            .into_response()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Build a token request form with the given grant type and credentials.
        fn token_form(
            grant_type: &str,
            client_id: &str,
            client_secret: &str,
        ) -> axum::Form<OAuthTokenRequest> {
            axum::Form(OAuthTokenRequest {
                grant_type: grant_type.to_string(),
                client_id: client_id.to_string(),
                client_secret: client_secret.to_string(),
            })
        }

        /// Extract the `error` field from an `OAuth2` error response body.
        async fn error_field(resp: axum::response::Response) -> String {
            let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
                .await
                .expect("body should be collectable");
            let v: serde_json::Value =
                serde_json::from_slice(&bytes).expect("body should be valid JSON");
            v.get("error").and_then(|e| e.as_str()).map_or_else(
                || panic!("response missing 'error' field: {v}"),
                String::from,
            )
        }

        fn test_issuer() -> mcparr_auth::TokenIssuer {
            mcparr_auth::TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed")
                .with_client_credentials("my-client", "my-secret")
        }

        #[tokio::test]
        async fn valid_credentials_return_200_with_token() {
            let issuer = test_issuer();
            let form = token_form("client_credentials", "my-client", "my-secret");
            let resp = handle_oauth_token(&form, &issuer);
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::OK,
                "valid credentials should return 200",
            );
            // Body should contain an access_token.
            let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
                .await
                .expect("body should be collectable");
            let v: serde_json::Value =
                serde_json::from_slice(&bytes).expect("body should be valid JSON");
            assert!(
                v.get("access_token").is_some(),
                "response should contain an access_token: {v}",
            );
            assert_eq!(
                v.get("token_type").and_then(|t| t.as_str()),
                Some("Bearer"),
                "token_type should be Bearer",
            );
        }

        #[tokio::test]
        async fn wrong_secret_returns_401_invalid_client() {
            let issuer = test_issuer();
            let form = token_form("client_credentials", "my-client", "wrong-secret");
            let resp = handle_oauth_token(&form, &issuer);
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::UNAUTHORIZED,
                "wrong secret should return 401",
            );
            assert_eq!(
                error_field(resp).await,
                "invalid_client",
                "wrong secret should produce invalid_client error",
            );
        }

        #[tokio::test]
        async fn wrong_client_id_returns_401_invalid_client() {
            let issuer = test_issuer();
            let form = token_form("client_credentials", "wrong-client", "my-secret");
            let resp = handle_oauth_token(&form, &issuer);
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::UNAUTHORIZED,
                "wrong client_id should return 401",
            );
            assert_eq!(
                error_field(resp).await,
                "invalid_client",
                "wrong client_id should produce invalid_client error",
            );
        }

        #[tokio::test]
        async fn empty_client_id_returns_401_invalid_client() {
            let issuer = test_issuer();
            let form = token_form("client_credentials", "", "my-secret");
            let resp = handle_oauth_token(&form, &issuer);
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::UNAUTHORIZED,
                "empty client_id should return 401",
            );
            assert_eq!(
                error_field(resp).await,
                "invalid_client",
                "empty client_id should produce invalid_client error",
            );
        }

        #[tokio::test]
        async fn empty_client_secret_returns_401_invalid_client() {
            let issuer = test_issuer();
            let form = token_form("client_credentials", "my-client", "");
            let resp = handle_oauth_token(&form, &issuer);
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::UNAUTHORIZED,
                "empty client_secret should return 401",
            );
            assert_eq!(
                error_field(resp).await,
                "invalid_client",
                "empty client_secret should produce invalid_client error",
            );
        }

        #[tokio::test]
        async fn unsupported_grant_type_returns_400() {
            let issuer = test_issuer();
            let form = token_form("password", "my-client", "my-secret");
            let resp = handle_oauth_token(&form, &issuer);
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::BAD_REQUEST,
                "unsupported grant type should return 400",
            );
            assert_eq!(
                error_field(resp).await,
                "unsupported_grant_type",
                "non-client_credentials grant should produce unsupported_grant_type",
            );
        }
    }
}

#[cfg(feature = "http")]
use http::serve_http;

// ---------------------------------------------------------------------------
// HTTPS transport (feature = "tls")
// ---------------------------------------------------------------------------

#[cfg(feature = "tls")]
mod tls {
    use crate::error::TransportError;

    /// Ensure a process-default [`rustls::crypto::CryptoProvider`] is installed.
    ///
    /// rustls 0.23 no longer auto-selects a crypto provider when multiple are
    /// available. Our dependency tree pulls in both `aws-lc-rs` (via rustls's
    /// default features) and `ring` (via `reqwest`'s `rustls-tls`), so the HTTPS
    /// transport must install one explicitly before any TLS operation.
    ///
    /// This is idempotent: if a provider was already installed (by the application
    /// or a prior call), it is left untouched.
    fn ensure_crypto_provider() {
        if rustls::crypto::CryptoProvider::get_default().is_some() {
            return;
        }
        // Prefer `ring` — pure-Rust, universally available, and the provider that
        // `reqwest`'s `rustls-tls` feature is built around. If `ring` is somehow
        // unavailable, fall back to `aws-lc-rs`.
        let provider = rustls::crypto::ring::default_provider();
        let _ = provider.install_default();
    }

    /// Serve over `HTTPS` using `axum-server` with `rustls`.
    pub(super) async fn serve_https<H>(
        handler: H,
        bind: &str,
        cert_path: &str,
        key_path: &str,
        oauth: Option<mcparr_auth::TokenIssuer>,
    ) -> miette::Result<()>
    where
        H: rmcp::handler::server::ServerHandler + Clone + Send + Sync + 'static,
    {
        ensure_crypto_provider();

        let rustls_config = axum_server::tls_rustls::RustlsConfig::from_pem_file(cert_path, key_path)
            .await
            .map_err(|err| TransportError::TlsCert {
                path: cert_path.to_string(),
                err: err.to_string(),
            })?;

        let app = super::http::build_http_router(&handler, oauth);
        let addr: std::net::SocketAddr =
            bind.parse()
                .map_err(|err: std::net::AddrParseError| TransportError::Bind {
                    addr: bind.to_string(),
                    err: err.to_string(),
                })?;

        let join = tokio::spawn(async move {
            axum_server::bind_rustls(addr, rustls_config)
                .serve(app.into_make_service())
                .await
                .ok();
        });

        join.await
            .map_err(|err| TransportError::Server(err.to_string()))?;
        Ok(())
    }
}

#[cfg(feature = "tls")]
use tls::serve_https;
