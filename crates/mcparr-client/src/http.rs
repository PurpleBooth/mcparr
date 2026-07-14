//! Shared `HTTP` helpers used by all three typed clients.
//!
//! Centralising [`ensure_success`] here avoids duplicating the same function
//! across [`ServarrClient`](crate::ServarrClient),
//! [`QbittorrentClient`](crate::QbittorrentClient), and
//! [`SabnzbdClient`](crate::SabnzbdClient).

use crate::error::ClientError;

/// Convert a non-success `HTTP` response into a [`ClientError::BadStatus`].
///
/// On success the response is returned untouched so that the caller can
/// continue deserialising the body.
///
/// # Errors
///
/// Returns [`ClientError::BadStatus`] when the upstream replies with a
/// non-success `HTTP` status.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::ensure_success;
///
/// let response = reqwest::get("http://localhost:8989/api/v3/system/status").await?;
/// let response = ensure_success(response).await?;
/// println!("status: {}", response.status());
/// # Ok(())
/// # }
/// ```
pub async fn ensure_success(response: reqwest::Response) -> Result<reqwest::Response, ClientError> {
    if response.status().is_success() {
        Ok(response)
    } else {
        let status = response.status().as_u16();
        let body = response.text().await.unwrap_or_default();
        Err(ClientError::BadStatus { status, body })
    }
}
