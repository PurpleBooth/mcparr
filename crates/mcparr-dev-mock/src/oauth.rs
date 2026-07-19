//! Fake `OAuth2` token endpoint for integration tests.
//!
//! Implements `POST /oauth2/token` accepting the `client_credentials` grant
//! type. The endpoint validates the client ID and secret against values
//! configured at startup, and returns a `JSON` token response. It also supports
//! returning custom errors, malformed bodies, and configurable expiry to test
//! every code path in [`TokenManager`](mcparr_client::TokenManager).

use std::sync::Arc;

use axum::extract::{Form, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Query parameters received by the fake token endpoint.
#[derive(Debug, serde::Deserialize)]
pub struct TokenRequest {
    /// Must be `client_credentials`.
    pub grant_type: String,
    /// The `OAuth2` client ID.
    pub client_id: String,
    /// The `OAuth2` client secret.
    pub client_secret: String,
}

/// The `JSON` body returned on a successful token request.
#[derive(Debug, Serialize)]
pub struct TokenResponseBody {
    /// The bearer token value.
    pub access_token: String,
    /// Lifetime in seconds.
    pub expires_in: u64,
}

/// Shared configuration for the fake `OAuth2` endpoint.
#[derive(Clone, Debug)]
pub struct OAuthState {
    /// The client ID that the endpoint accepts.
    pub client_id: String,
    /// The client secret that the endpoint accepts.
    pub client_secret: String,
    /// The token value to return on success.
    pub access_token: String,
    /// Token lifetime in seconds.
    pub expires_in: u64,
    /// If `true`, return a malformed `JSON` body instead of a valid token.
    pub malformed: bool,
    /// If `true`, return a `500` error instead of a token.
    pub server_error: bool,
}

/// Assemble the `OAuth2` router.
pub fn router(state: Arc<OAuthState>) -> axum::Router {
    axum::Router::new()
        .route("/oauth2/token", axum::routing::post(token_endpoint))
        .with_state(state)
}

/// `POST /oauth2/token` — the fake token endpoint.
async fn token_endpoint(
    State(state): State<Arc<OAuthState>>,
    Form(form): Form<TokenRequest>,
) -> Response {
    if state.server_error {
        return (StatusCode::INTERNAL_SERVER_ERROR, "internal error").into_response();
    }

    if form.grant_type != "client_credentials" {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(serde_json::json!({
                "error": "unsupported_grant_type",
                "error_description": "only client_credentials is supported"
            })),
        )
            .into_response();
    }

    if form.client_id != state.client_id || form.client_secret != state.client_secret {
        return (
            StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({
                "error": "invalid_client",
                "error_description": "client credentials are invalid"
            })),
        )
            .into_response();
    }

    if state.malformed {
        return (StatusCode::OK, "not valid json").into_response();
    }

    let body = TokenResponseBody {
        access_token: state.access_token.clone(),
        expires_in: state.expires_in,
    };

    (StatusCode::OK, axum::Json(body)).into_response()
}
