//! `JWT` token validation against `JWKS`.

use std::sync::Arc;

use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{DecodingKey, Validation, decode_header};
use serde::Deserialize;

use crate::authenticator::{Authenticator, Credentials};
use crate::error::AuthError;
use crate::jwks::{JwksClient, SsrfConfig};

/// Claims validated from the `JWT`.
///
/// The actual validation (signature, `iss`, `aud`, `exp`) is handled by the
/// `jsonwebtoken` crate's [`Validation`] configuration. This struct exists only
/// to ensure the token body deserialises as valid `JSON`.
#[derive(Debug, Deserialize)]
struct Claims {}

/// Configuration for `JWT`/`OIDC` token validation.
#[derive(Debug, Clone)]
pub struct AuthValidation {
    /// The expected `iss` claim value (the identity provider's issuer `URL`).
    pub issuer: String,
    /// The expected `aud` claim value (identifies this `MCP` server to the
    /// identity provider).
    pub audience: String,
}

/// An `OIDC` authentication provider that validates `JWT` bearer tokens.
///
/// Construct with [`AuthProvider::new`], then call [`AuthProvider::validate`]
/// to verify a token.
#[derive(Debug)]
pub struct AuthProvider {
    /// Validation configuration (issuer, audience).
    config: AuthValidation,
    /// The `JWKS` client for fetching signing keys.
    jwks: JwksClient,
}

impl AuthProvider {
    /// Construct a new [`AuthProvider`] that fetches signing keys from the
    /// given `JWKS` endpoint and validates tokens against the given issuer and
    /// audience.
    ///
    /// Uses the strictest [`SsrfConfig`] (no allowlist).
    #[must_use]
    pub fn new(jwks_url: impl Into<String>, config: AuthValidation) -> Self {
        Self::with_ssrf_config(jwks_url, config, SsrfConfig::default())
    }

    /// Construct a new [`AuthProvider`] with a custom [`SsrfConfig`].
    ///
    /// Use this in development to allow `localhost` or other internal hosts.
    #[must_use]
    pub fn with_ssrf_config(
        jwks_url: impl Into<String>,
        config: AuthValidation,
        ssrf: SsrfConfig,
    ) -> Self {
        Self {
            config,
            jwks: JwksClient::with_ssrf_config(jwks_url, ssrf),
        }
    }

    /// Validate a `JWT` bearer token.
    ///
    /// Verifies the signature using keys from the `JWKS` endpoint, checks the
    /// `iss` and `aud` claims match the configured values, and confirms the
    /// token has not expired.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] if the token is missing, malformed, expired,
    /// signed by an untrusted key, or has mismatched `iss`/`aud` claims.
    pub async fn validate(&self, token: &str) -> Result<(), AuthError> {
        let header =
            decode_header(token).map_err(|err| AuthError::InvalidFormat(err.to_string()))?;

        let kid = header.kid.ok_or_else(|| {
            AuthError::InvalidFormat("token header missing 'kid' field".to_string())
        })?;

        let jwk: Arc<Jwk> = self.jwks.find_key(&kid).await?;

        let decoding_key = DecodingKey::from_jwk(&jwk)
            .map_err(|err| AuthError::InvalidSignature(err.to_string()))?;

        let mut validation = Validation::new(header.alg);
        validation.validate_exp = true;
        validation.set_audience(&[&self.config.audience]);
        validation.set_issuer(&[&self.config.issuer]);

        let token_data = jsonwebtoken::decode::<Claims>(token, &decoding_key, &validation)
            .map_err(|err| match err.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::Expired,
                jsonwebtoken::errors::ErrorKind::InvalidIssuer => AuthError::IssuerMismatch {
                    expected: self.config.issuer.clone(),
                    actual: "unknown".to_string(),
                },
                jsonwebtoken::errors::ErrorKind::InvalidAudience => AuthError::AudienceMismatch {
                    expected: self.config.audience.clone(),
                },
                _ => AuthError::InvalidSignature(err.to_string()),
            })?;

        let _ = token_data.claims;

        Ok(())
    }
}

impl Authenticator for AuthProvider {
    fn authenticate<'a>(
        &'a self,
        credentials: &'a Credentials,
    ) -> std::pin::Pin<
        std::boxed::Box<dyn std::future::Future<Output = Result<(), AuthError>> + Send + 'a>,
    > {
        std::boxed::Box::pin(async move {
            let raw = credentials
                .authorization
                .as_deref()
                .or_else(|| credentials.meta.get("authorization").map(String::as_str))
                .ok_or(AuthError::MissingToken)?;

            let token = raw
                .strip_prefix("Bearer ")
                .or_else(|| raw.strip_prefix("bearer "))
                .ok_or_else(|| {
                    AuthError::InvalidFormat(
                        "authorization value must be 'Bearer <token>'".to_string(),
                    )
                })?;

            self.validate(token).await
        })
    }
}
