//! Shared state threaded through the `axum` router.
//!
//! [`SharedState`] is constructed once (cloning the `API` key into an
//! [`Arc`]) and inserted into the router via
//! [`axum::extract::State`]. Each handler reads the configured `API` key from
//! it to validate incoming credentials.

use std::sync::Arc;

/// Immutable shared configuration handed to every route handler.
///
/// The `api_key` is the value callers must present — either via the
/// `X-Api-Key` header (`Servarr`), the `SID` cookie (`qBittorrent`), or the
/// `apikey` query parameter (`SABnzbd`).
#[derive(Clone, Debug)]
pub struct SharedState {
    /// The canonical `API` key accepted by all three `API` families.
    api_key: Arc<str>,
}

impl SharedState {
    /// Create a new shared state holding the given `API` key.
    #[must_use]
    pub fn new(api_key: &str) -> Self {
        Self {
            api_key: Arc::from(api_key),
        }
    }

    /// The `API` key that authenticates requests to the mock server.
    #[must_use]
    pub fn api_key(&self) -> &str {
        &self.api_key
    }
}
