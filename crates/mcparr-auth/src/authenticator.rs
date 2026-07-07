//! Composable authentication trait for `MCP` server access control.
//!
//! Each deployment may compose one or more [`Authenticator`] implementations.
//! The `MCP` server accepts a request if *any* configured authenticator
//! succeeds, matching the additive auth policy described in the project
//! specification.
//!
//! Built-in implementations:
//!
//! - [`StaticTokenAuthenticator`] - validates a caller-supplied header value
//!   against a configured static token (auth mode #1).
//! - [`AuthProvider`] (in [`crate::validator`]) - validates `JWT` bearer tokens
//!   against a `JWKS` endpoint (auth mode #2).

use std::collections::HashMap;

use subtle::ConstantTimeEq;

use crate::error::AuthError;

/// A single credential check extracted from an `MCP` request.
///
/// The `MCP` `initialize` request may carry credentials in its `_meta` map or
/// in dedicated headers (for the `HTTP` transports). The server normalises
/// these into a [`Credentials`] value before passing it to each
/// [`Authenticator`].
#[derive(Debug, Clone)]
pub struct Credentials {
    /// The raw `_meta` map from the `initialize` request (may be empty).
    pub meta: HashMap<String, String>,
    /// The `Authorization` header value, if present (e.g. `Bearer <token>`).
    pub authorization: Option<String>,
    /// All other `HTTP` headers, keyed by lowercased name.
    pub headers: HashMap<String, String>,
}

impl Credentials {
    /// Construct an empty [`Credentials`] (no credentials supplied).
    #[must_use]
    pub fn empty() -> Self {
        Self {
            meta: HashMap::new(),
            authorization: None,
            headers: HashMap::new(),
        }
    }

    /// Construct [`Credentials`] from a set of `HTTP` headers, extracting the
    /// `Authorization` header into its own field for convenience.
    #[must_use]
    pub fn from_headers(headers: HashMap<String, String>) -> Self {
        let authorization = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("authorization"))
            .map(|(_, v)| v.clone());
        Self {
            meta: HashMap::new(),
            authorization,
            headers,
        }
    }

    /// Add a `_meta` entry (used by the `stdio` transport, where credentials
    /// arrive in the `initialize` request's `_meta` map rather than `HTTP`
    /// headers).
    #[must_use]
    pub fn with_meta(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.meta.insert(key.into(), value.into());
        self
    }
}

/// An authenticator that decides whether a given [`Credentials`] value grants
/// access to the `MCP` server.
///
/// Implementations are composable: the server holds a list of authenticators
/// and accepts the request if *any* one succeeds. This allows combining a
/// static token, a `JWKS`-backed bearer check, etc. without any single
/// authenticator needing to know about the others.
pub trait Authenticator: Send + Sync + 'static {
    /// Validate the supplied [`Credentials`].
    ///
    /// Returns `Ok(())` if the credentials are accepted, or an [`AuthError`]
    /// describing why they were rejected.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] when the credentials are missing, malformed,
    /// expired, or otherwise invalid.
    fn authenticate<'a>(
        &'a self,
        credentials: &'a Credentials,
    ) -> std::pin::Pin<
        std::boxed::Box<dyn std::future::Future<Output = Result<(), AuthError>> + Send + 'a>,
    >;
}

/// An [`Authenticator`] that validates a caller-supplied header value against
/// a configured static token.
///
/// This implements auth mode #1 from the specification: the caller supplies
/// a token in a header whose name is user-configurable (e.g.
/// `X-MCP-Token: <value>`).
#[derive(Debug, Clone)]
pub struct StaticTokenAuthenticator {
    /// The header name the caller must supply (case-insensitive on lookup).
    header_name: String,
    /// The expected token value.
    expected_token: String,
}

impl StaticTokenAuthenticator {
    /// Construct a new [`StaticTokenAuthenticator`] that expects the given
    /// `header_name` to contain `expected_token`.
    #[must_use]
    pub fn new(header_name: impl Into<String>, expected_token: impl Into<String>) -> Self {
        Self {
            header_name: header_name.into(),
            expected_token: expected_token.into(),
        }
    }
}

impl Authenticator for StaticTokenAuthenticator {
    fn authenticate<'a>(
        &'a self,
        credentials: &'a Credentials,
    ) -> std::pin::Pin<
        std::boxed::Box<dyn std::future::Future<Output = Result<(), AuthError>> + Send + 'a>,
    > {
        std::boxed::Box::pin(async move {
            let supplied = credentials
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(&self.header_name))
                .map(|(_, v)| v.as_str())
                .or_else(|| credentials.meta.get(&self.header_name).map(String::as_str))
                .ok_or_else(|| AuthError::MissingHeader {
                    name: self.header_name.clone(),
                })?;

            // Constant-time comparison to avoid leaking timing information about
            // the length of the matching prefix (timing side-channel attack).
            // `ct_eq` requires equal-length slices, so we guard on length first;
            // the length check itself is fine because token length is not secret.
            let expected_bytes = self.expected_token.as_bytes();
            let supplied_bytes = supplied.as_bytes();
            if expected_bytes.len() == supplied_bytes.len()
                && bool::from(expected_bytes.ct_eq(supplied_bytes))
            {
                Ok(())
            } else {
                Err(AuthError::TokenMismatch)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "X-MCP-Token";
    const TOKEN: &str = "secret-token-123";

    fn authenticator() -> StaticTokenAuthenticator {
        StaticTokenAuthenticator::new(HEADER, TOKEN)
    }

    fn header_credentials() -> Credentials {
        let mut headers = HashMap::new();
        headers.insert(HEADER.to_string(), TOKEN.to_string());
        Credentials::from_headers(headers)
    }

    mod static_token_authenticator {
        use super::*;

        #[tokio::test]
        async fn accepts_a_matching_header_token() {
            let auth = authenticator();
            let creds = header_credentials();
            let result = auth.authenticate(&creds).await;
            assert!(
                result.is_ok(),
                "a matching header token should be accepted, got {result:?}",
            );
        }

        #[tokio::test]
        async fn rejects_a_wrong_token_value() {
            let auth = authenticator();
            let mut headers = HashMap::new();
            headers.insert(HEADER.to_string(), "wrong".to_string());
            let creds = Credentials::from_headers(headers);
            let error = auth
                .authenticate(&creds)
                .await
                .expect_err("a wrong token should be rejected");
            assert!(
                matches!(error, AuthError::TokenMismatch),
                "expected TokenMismatch for a wrong token, got {error:?}",
            );
        }

        #[tokio::test]
        async fn rejects_a_token_with_matching_prefix_but_wrong_suffix() {
            // A token that shares the entire prefix but differs in the last
            // byte must still be rejected — this is the exact case a timing
            // side-channel attack would try to exploit, and must not be
            // accepted by a short-circuiting comparison.
            let auth = authenticator();
            let wrong = format!("{}X", &TOKEN[..TOKEN.len() - 1]);
            let mut headers = HashMap::new();
            headers.insert(HEADER.to_string(), wrong);
            let creds = Credentials::from_headers(headers);
            let error = auth
                .authenticate(&creds)
                .await
                .expect_err("a prefix-matching token must be rejected");
            assert!(
                matches!(error, AuthError::TokenMismatch),
                "expected TokenMismatch for a prefix-matching token, got {error:?}",
            );
        }

        #[tokio::test]
        async fn rejects_when_header_is_missing() {
            let auth = authenticator();
            let creds = Credentials::empty();
            let error = auth
                .authenticate(&creds)
                .await
                .expect_err("a missing header should be rejected");
            assert!(
                matches!(error, AuthError::MissingHeader { ref name } if name == HEADER),
                "expected MissingHeader for a missing header, got {error:?}",
            );
        }

        #[tokio::test]
        async fn accepts_token_from_meta_when_header_absent() {
            let auth = authenticator();
            let creds = Credentials::empty().with_meta(HEADER, TOKEN);
            let result = auth.authenticate(&creds).await;
            assert!(
                result.is_ok(),
                "a matching _meta token should be accepted, got {result:?}",
            );
        }

        #[tokio::test]
        async fn header_name_lookup_is_case_insensitive() {
            let auth = authenticator();
            let mut headers = HashMap::new();
            headers.insert("x-mcp-token".to_string(), TOKEN.to_string());
            let creds = Credentials::from_headers(headers);
            let result = auth.authenticate(&creds).await;
            assert!(
                result.is_ok(),
                "header lookup should be case-insensitive, got {result:?}",
            );
        }
    }
}
