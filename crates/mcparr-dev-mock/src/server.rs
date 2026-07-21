//! The [`MockServer`] — an in-process `axum` server covering all three `API`
//! families.
//!
//! [`MockServer::start`] binds a `TCP` listener to `127.0.0.1:0`, spawns the
//! server in a background `tokio` task, and returns a handle holding the base
//! `URL` and accepted `API` key. The server runs for as long as the returned
//! [`MockServer`] is alive; dropping it aborts the background task.

use std::net::SocketAddr;
use std::sync::Arc;

use miette::Result;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::bazarr;
use crate::error::MockServerError;
use crate::kapowarr;
use crate::lazylibrarian;
use crate::mylar;
use crate::nzbget;
use crate::overseerr;
use crate::qbittorrent;
use crate::sabnzbd;
use crate::servarr;
use crate::state::SharedState;

/// An in-process mock `HTTP` server serving the `Servarr`, `qBittorrent`, and
/// `SABnzbd` `API` families on a single random port.
///
/// Construct with [`MockServer::start`]. The server is aborted when this value
/// is dropped.
pub struct MockServer {
    /// Bound local socket address (`127.0.0.1:{port}`).
    addr: SocketAddr,
    /// The `API` key accepted by all three families.
    api_key: Arc<str>,
    /// Handle to the background `axum` serving task; aborted on drop.
    join: Option<JoinHandle<()>>,
}

impl MockServer {
    /// Start a new mock server bound to `127.0.0.1:0`.
    ///
    /// The returned future resolves once the listener is bound and the serving
    /// task has been spawned. `api_key` is the single credential accepted by
    /// all three `API` families.
    ///
    /// # Errors
    ///
    /// Returns [`MockServerError::BindFailed`] when the `TCP` listener cannot be
    /// bound.
    pub async fn start(api_key: &str) -> Result<Self, MockServerError> {
        Self::start_on_port(api_key, 0).await
    }

    /// Start a mock server bound to `127.0.0.1:port`.
    ///
    /// Pass `0` to let the operating system choose an ephemeral port (matching
    /// [`MockServer::start`]). A fixed port is used by the standalone
    /// `mcparr-dev-mock-server` binary so specdown acceptance tests can wait on
    /// a known port via `ready_when`.
    ///
    /// # Errors
    ///
    /// Returns [`MockServerError::BindFailed`] when the `TCP` listener cannot be
    /// bound.
    pub async fn start_on_port(api_key: &str, port: u16) -> Result<Self, MockServerError> {
        let bind_addr = format!("127.0.0.1:{port}");
        let listener = TcpListener::bind(bind_addr).await?;
        let addr = listener.local_addr()?;
        let state = SharedState::new(api_key);

        let app = router(state.clone());
        let join = tokio::spawn(async move {
            axum::serve(listener, app.into_make_service()).await.ok();
        });

        Ok(Self {
            addr,
            api_key: Arc::from(api_key),
            join: Some(join),
        })
    }

    /// Start a mock server with an additional `GET /jwks` endpoint serving the
    /// given `JWKS` document. Used by `mcparr-auth` integration tests to
    /// validate `OIDC` token verification against a real key set.
    ///
    /// # Errors
    ///
    /// Returns [`MockServerError::BindFailed`] when the `TCP` listener cannot be
    /// bound.
    pub async fn start_with_jwks(
        api_key: &str,
        jwks: &serde_json::Value,
    ) -> Result<Self, MockServerError> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let state = SharedState::new(api_key);

        let jwks = Arc::new(jwks.clone());
        let app = router_with_jwks(state.clone(), jwks);
        let join = tokio::spawn(async move {
            axum::serve(listener, app.into_make_service()).await.ok();
        });

        Ok(Self {
            addr,
            api_key: Arc::from(api_key),
            join: Some(join),
        })
    }

    /// Start a mock server with an additional `POST /oauth2/token` endpoint
    /// for `OAuth2` client-credentials flow integration tests. The media `API`
    /// routes are served alongside the token endpoint on the same port.
    ///
    /// # Errors
    ///
    /// Returns [`MockServerError::BindFailed`] when the `TCP` listener cannot be
    /// bound.
    pub async fn start_with_oauth(
        api_key: &str,
        oauth_state: Arc<crate::oauth::OAuthState>,
    ) -> Result<Self, MockServerError> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let state = SharedState::new(api_key);

        let app = router(state.clone()).merge(crate::oauth::router(oauth_state));
        let join = tokio::spawn(async move {
            axum::serve(listener, app.into_make_service()).await.ok();
        });

        Ok(Self {
            addr,
            api_key: Arc::from(api_key),
            join: Some(join),
        })
    }

    /// Base `URL` of the running mock server, e.g. `http://127.0.0.1:43221`.
    #[must_use]
    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// The `API` key accepted by all three `API` families.
    #[must_use]
    pub fn api_key(&self) -> &str {
        &self.api_key
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        if let Some(join) = self.join.take() {
            join.abort();
        }
    }
}

/// Assemble the top-level router combining all `API` families.
fn router(state: SharedState) -> axum::Router {
    axum::Router::new()
        .merge(servarr::router())
        .merge(bazarr::router())
        .merge(kapowarr::router())
        .merge(lazylibrarian::router())
        .merge(mylar::router())
        .merge(nzbget::router())
        .merge(overseerr::router())
        .merge(qbittorrent::router())
        .merge(sabnzbd::router())
        .with_state(state)
}

/// Assemble the top-level router with an additional `GET /jwks` endpoint.
fn router_with_jwks(state: SharedState, jwks: Arc<serde_json::Value>) -> axum::Router {
    axum::Router::new()
        .merge(servarr::router())
        .merge(bazarr::router())
        .merge(kapowarr::router())
        .merge(lazylibrarian::router())
        .merge(mylar::router())
        .merge(nzbget::router())
        .merge(overseerr::router())
        .merge(qbittorrent::router())
        .merge(sabnzbd::router())
        .route(
            "/jwks",
            axum::routing::get(move || {
                let jwks = jwks.clone();
                async move { axum::Json(jwks.as_ref().clone()) }
            }),
        )
        .with_state(state)
}
