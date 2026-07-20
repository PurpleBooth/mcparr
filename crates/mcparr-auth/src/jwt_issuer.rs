//! Ephemeral `JWT` issuer for `OAuth2` client-credentials (auth mode #3).
//!
//! [`TokenIssuer`] generates an `RSA` 2048 key pair at construction time and
//! uses it to sign short-lived `JWT`s. The public key is exposed as a `JWKS`
//! document via [`TokenIssuer::jwks`] so that existing `JWKS`-backed
//! validators (or any standards-compliant client) can verify the tokens.
//!
//! Keys are ephemeral: they exist only in memory for the lifetime of the
//! process. A restart rotates the key pair, invalidating all previously
//! issued tokens.

use base64::Engine;
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use rand::rngs::OsRng;
use rsa::RsaPrivateKey;
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use rsa::traits::PublicKeyParts;
use serde_json::{Value, json};
use subtle::ConstantTimeEq;

use crate::authenticator::{Authenticator, Credentials};
use crate::error::AuthError;

/// A `JWT` issuer with an ephemeral `RSA` key pair.
///
/// Construct with [`TokenIssuer::new`], providing the issuer `URL` and the
/// default audience claim for issued tokens. Call [`TokenIssuer::issue_token`]
/// to sign a new short-lived `JWT`, or [`TokenIssuer::jwks`] to publish the
/// public key for validation.
///
/// When the issuer is wired into an `HTTP`/`HTTPS` transport, the
/// `POST /oauth/token` endpoint validates the `client_id` / `client_secret`
/// supplied by the caller against [`TokenIssuer::client_id`] and
/// `TokenIssuer::client_secret`. Set them with
/// [`TokenIssuer::with_client_credentials`].
pub struct TokenIssuer {
    /// The `iss` claim placed in every issued token.
    issuer: String,
    /// The `aud` claim placed in every issued token.
    audience: String,
    /// The `RSA` private key in `PEM` form (for both encoding and decoding).
    pem: String,
    /// The `JSON` Web Key representation of the public key.
    jwk: Value,
    /// Pre-built encoding key for `jsonwebtoken`.
    encoding_key: EncodingKey,
    /// Key `ID` (`kid`) placed in the `JWT` header.
    kid: String,
    /// Expected `client_id` for `client_credentials` grant requests.
    /// When `None`, any non-empty `client_id` is accepted.
    client_id: Option<String>,
    /// Expected `client_secret` for `client_credentials` grant requests.
    /// When `None`, any non-empty `client_secret` is accepted.
    client_secret: Option<String>,
}

impl std::fmt::Debug for TokenIssuer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenIssuer")
            .field("issuer", &self.issuer)
            .field("audience", &self.audience)
            .field("pem", &"[redacted]")
            .field("jwk", &self.jwk)
            .field("encoding_key", &"[redacted]")
            .field("kid", &self.kid)
            .field("client_id", &self.client_id.as_ref().map(|_| "[redacted]"))
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

impl TokenIssuer {
    /// Construct a new [`TokenIssuer`], generating a fresh `RSA` 2048 key pair.
    ///
    /// `issuer` is placed in the `iss` claim of every token; `audience` in the
    /// `aud` claim.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::KeyGenerationFailed`] if `RSA` key generation or
    /// encoding fails.
    pub fn new(issuer: impl Into<String>, audience: impl Into<String>) -> Result<Self, AuthError> {
        let issuer = issuer.into();
        let audience = audience.into();

        let mut rng = OsRng;
        let private_key = RsaPrivateKey::new(&mut rng, 2048)
            .map_err(|err| AuthError::KeyGenerationFailed(err.to_string()))?;

        let der = private_key
            .to_pkcs8_der()
            .map_err(|err| AuthError::KeyGenerationFailed(err.to_string()))?;
        let pem_zero = der
            .to_pem("PRIVATE KEY", LineEnding::LF)
            .map_err(|err| AuthError::KeyGenerationFailed(err.to_string()))?;
        let pem = (*pem_zero).clone();
        let encoding_key = EncodingKey::from_rsa_pem(pem.as_bytes())
            .map_err(|err| AuthError::KeyGenerationFailed(err.to_string()))?;

        let n =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(private_key.n().to_bytes_be());
        let e =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(private_key.e().to_bytes_be());
        let kid = "mcparr-issuer-1".to_string();
        let jwk = json!({
            "kty": "RSA",
            "use": "sig",
            "alg": "RS256",
            "kid": kid,
            "n": n,
            "e": e,
        });

        Ok(Self {
            issuer,
            audience,
            pem,
            jwk,
            encoding_key,
            kid,
            client_id: None,
            client_secret: None,
        })
    }

    /// Set the expected `client_id` and `client_secret` for
    /// `client_credentials` grant requests against `POST /oauth/token`.
    ///
    /// When set, the token endpoint rejects requests whose `client_id` or
    /// `client_secret` do not match. When left unset (the default), any
    /// non-empty credentials are accepted.
    #[must_use]
    pub fn with_client_credentials(
        mut self,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        self.client_id = Some(client_id.into());
        self.client_secret = Some(client_secret.into());
        self
    }

    /// Return the expected `client_id` for `client_credentials` grants, if set.
    #[must_use]
    pub fn client_id(&self) -> Option<&str> {
        self.client_id.as_deref()
    }

    /// Return whether the supplied credentials match the configured
    /// `client_id` / `client_secret`.
    ///
    /// Returns `true` when no credentials are configured (open mode) or when
    /// both the `client_id` and `client_secret` match the configured values.
    ///
    /// Comparisons use constant-time byte comparison (`subtle::ConstantTimeEq`)
    /// to mitigate timing side-channels. The comparison still short-circuits on
    /// differing lengths (the length of a credential is not treated as secret),
    /// but for equal-length inputs no byte-value-dependent timing is leaked.
    #[must_use]
    pub fn credentials_match(&self, client_id: &str, client_secret: &str) -> bool {
        match (&self.client_id, &self.client_secret) {
            (Some(id), Some(secret)) => {
                constant_time_eq_str(client_id, id) && constant_time_eq_str(client_secret, secret)
            }
            _ => true,
        }
    }

    /// Return the `JWKS` document containing this issuer's public key.
    ///
    /// Suitable for serving at `GET /.well-known/jwks.json`.
    #[must_use]
    pub fn jwks(&self) -> Value {
        json!({ "keys": [self.jwk.clone()] })
    }

    /// Return the `issuer` `URL` configured for this issuer.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// Return the `audience` configured for this issuer.
    #[must_use]
    pub fn audience(&self) -> &str {
        &self.audience
    }

    /// Issue a signed `JWT` valid for `expires_in` seconds.
    ///
    /// The token includes `iss`, `aud`, `iat`, and `exp` claims. Additional
    /// claims from `extra` are merged in.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] if the token cannot be encoded or signed.
    pub fn issue_token(
        &self,
        subject: &str,
        expires_in: u64,
        extra: Value,
    ) -> Result<String, AuthError> {
        let now = Utc::now().timestamp();
        let exp = now + i64::try_from(expires_in).unwrap_or(3600);

        let mut claims = json!({
            "iss": self.issuer,
            "aud": self.audience,
            "sub": subject,
            "iat": now,
            "exp": exp,
        });

        if let Value::Object(ref mut map) = claims
            && let Value::Object(extra_map) = extra
        {
            for (k, v) in extra_map {
                map.insert(k, v);
            }
        }

        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.kid.clone());

        jsonwebtoken::encode(&header, &claims, &self.encoding_key)
            .map_err(|err| AuthError::InvalidFormat(err.to_string()))
    }

    /// Validate a `JWT` issued by this issuer using the in-memory public key.
    ///
    /// This is a convenience method so the server can validate the tokens it
    /// issues without a round-trip to its own `JWKS` endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] if the token is malformed, expired, or has
    /// mismatched `iss`/`aud` claims.
    pub fn validate(&self, token: &str) -> Result<(), AuthError> {
        use jsonwebtoken::{DecodingKey, Validation, decode, decode_header};

        let header =
            decode_header(token).map_err(|err| AuthError::InvalidFormat(err.to_string()))?;

        let jwk: jsonwebtoken::jwk::Jwk = serde_json::from_value(self.jwk.clone())
            .map_err(|err| AuthError::InvalidSignature(err.to_string()))?;

        let decoding_key = DecodingKey::from_jwk(&jwk)
            .map_err(|err| AuthError::InvalidSignature(err.to_string()))?;

        let mut validation = Validation::new(header.alg);
        validation.validate_exp = true;
        validation.set_audience(&[&self.audience]);
        validation.set_issuer(&[&self.issuer]);

        decode::<serde_json::Value>(token, &decoding_key, &validation)
            .map(|_| ())
            .map_err(|err| match err.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::Expired,
                jsonwebtoken::errors::ErrorKind::InvalidIssuer => AuthError::IssuerMismatch {
                    expected: self.issuer.clone(),
                    actual: "unknown".to_string(),
                },
                jsonwebtoken::errors::ErrorKind::InvalidAudience => AuthError::AudienceMismatch {
                    expected: self.audience.clone(),
                },
                _ => AuthError::InvalidSignature(err.to_string()),
            })
    }
}

/// Compare two strings in constant time (for equal-length inputs).
///
/// Returns `false` immediately when the lengths differ — credential lengths
/// are not treated as secret. For equal-length inputs the comparison runs in
/// time independent of the byte values via `subtle::ConstantTimeEq`.
fn constant_time_eq_str(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.as_bytes().ct_eq(b.as_bytes()).into()
}

impl Authenticator for TokenIssuer {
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

            self.validate(token)
        })
    }
}

impl Clone for TokenIssuer {
    fn clone(&self) -> Self {
        Self {
            issuer: self.issuer.clone(),
            audience: self.audience.clone(),
            pem: self.pem.clone(),
            jwk: self.jwk.clone(),
            encoding_key: self.encoding_key.clone(),
            kid: self.kid.clone(),
            client_id: self.client_id.clone(),
            client_secret: self.client_secret.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod issue_and_validate {
        use super::*;

        #[test]
        fn issued_token_validates_successfully() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            let token = issuer
                .issue_token("test-client", 3600, json!({}))
                .expect("token issuance should succeed");
            let result = issuer.validate(&token);
            assert!(
                result.is_ok(),
                "a freshly issued token should validate, got: {result:?}",
            );
        }

        #[test]
        fn expired_token_is_rejected() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            // Manually craft a token with a past expiry to avoid sleep-based flakiness.
            let now = Utc::now().timestamp();
            let mut header = Header::new(Algorithm::RS256);
            header.kid = Some(issuer.kid.clone());
            let claims = json!({
                "iss": issuer.issuer,
                "aud": issuer.audience,
                "sub": "test-client",
                "iat": now - 7200,
                "exp": now - 3600,
            });
            let token = jsonwebtoken::encode(&header, &claims, &issuer.encoding_key)
                .expect("manual token encoding should succeed");
            let error = issuer
                .validate(&token)
                .expect_err("an expired token should be rejected");
            assert!(
                matches!(error, AuthError::Expired),
                "expected Expired, got {error:?}",
            );
        }

        #[test]
        fn jwks_contains_rsa_public_key() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            let jwks = issuer.jwks();
            let keys = jwks
                .get("keys")
                .and_then(|v| v.as_array())
                .expect("jwks should have a keys array");
            assert!(!keys.is_empty(), "jwks should contain at least one key");
            assert_eq!(
                keys[0].get("kty").and_then(|v| v.as_str()),
                Some("RSA"),
                "the key type should be RSA",
            );
        }

        #[tokio::test]
        async fn authenticator_trait_accepts_valid_token() {
            use crate::authenticator::Credentials;
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            let token = issuer
                .issue_token("test-client", 3600, json!({}))
                .expect("token issuance should succeed");
            let mut headers = std::collections::HashMap::new();
            headers.insert("Authorization".to_string(), format!("Bearer {token}"));
            let creds = Credentials::from_headers(headers);
            let result = issuer.authenticate(&creds).await;
            assert!(
                result.is_ok(),
                "a valid bearer token should authenticate, got: {result:?}",
            );
        }

        #[test]
        fn token_with_wrong_issuer_is_rejected_with_issuer_mismatch() {
            // Craft a token signed by our key but with a foreign `iss` claim.
            // The `delete InvalidIssuer match arm` mutant falls through to the
            // generic InvalidSignature variant instead of IssuerMismatch.
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            let now = Utc::now().timestamp();
            let mut header = Header::new(Algorithm::RS256);
            header.kid = Some(issuer.kid.clone());
            let claims = json!({
                "iss": "https://wrong.example.com",
                "aud": issuer.audience,
                "sub": "test-client",
                "iat": now,
                "exp": now + 3600,
            });
            let token = jsonwebtoken::encode(&header, &claims, &issuer.encoding_key)
                .expect("manual token encoding should succeed");
            let error = issuer
                .validate(&token)
                .expect_err("a wrong-issuer token should be rejected");
            assert!(
                matches!(error, AuthError::IssuerMismatch { .. }),
                "expected IssuerMismatch for a wrong-issuer token, got: {error:?}",
            );
        }

        #[test]
        fn token_with_wrong_audience_is_rejected_with_audience_mismatch() {
            // Craft a token signed by our key but with a foreign `aud` claim.
            // The `delete InvalidAudience match arm` mutant falls through to
            // the generic InvalidSignature variant instead of AudienceMismatch.
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            let now = Utc::now().timestamp();
            let mut header = Header::new(Algorithm::RS256);
            header.kid = Some(issuer.kid.clone());
            let claims = json!({
                "iss": issuer.issuer,
                "aud": "wrong-audience",
                "sub": "test-client",
                "iat": now,
                "exp": now + 3600,
            });
            let token = jsonwebtoken::encode(&header, &claims, &issuer.encoding_key)
                .expect("manual token encoding should succeed");
            let error = issuer
                .validate(&token)
                .expect_err("a wrong-audience token should be rejected");
            assert!(
                matches!(error, AuthError::AudienceMismatch { .. }),
                "expected AudienceMismatch for a wrong-audience token, got: {error:?}",
            );
        }
    }

    mod client_credentials {
        use super::*;

        #[test]
        fn open_mode_accepts_any_non_empty_credentials() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            assert!(
                issuer.credentials_match("any-client", "any-secret"),
                "without configured credentials, any non-empty pair should match",
            );
        }

        #[test]
        fn configured_credentials_match_correct_pair() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed")
                .with_client_credentials("my-client", "my-secret");
            assert!(
                issuer.credentials_match("my-client", "my-secret"),
                "the configured client_id and client_secret should match",
            );
        }

        #[test]
        fn configured_credentials_reject_wrong_client_id() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed")
                .with_client_credentials("my-client", "my-secret");
            assert!(
                !issuer.credentials_match("wrong-client", "my-secret"),
                "a wrong client_id should not match",
            );
        }

        #[test]
        fn configured_credentials_reject_wrong_secret() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed")
                .with_client_credentials("my-client", "my-secret");
            assert!(
                !issuer.credentials_match("my-client", "wrong-secret"),
                "a wrong client_secret should not match",
            );
        }

        #[test]
        fn client_id_accessor_returns_configured_value() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed")
                .with_client_credentials("my-client", "my-secret");
            assert_eq!(
                issuer.client_id(),
                Some("my-client"),
                "client_id accessor should return the configured value",
            );
        }

        #[test]
        fn client_id_accessor_returns_none_by_default() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            assert!(
                issuer.client_id().is_none(),
                "client_id accessor should return None when not configured",
            );
        }
    }

    mod accessors_and_debug {
        use super::*;
        use jsonwebtoken::DecodingKey;

        #[test]
        fn issuer_accessor_returns_configured_value() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            assert_eq!(
                issuer.issuer(),
                "https://mcp.example.com",
                "issuer accessor should return the configured issuer URL",
            );
        }

        #[test]
        fn audience_accessor_returns_configured_value() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "expected-audience")
                .expect("issuer construction should succeed");
            assert_eq!(
                issuer.audience(),
                "expected-audience",
                "audience accessor should return the configured audience",
            );
        }

        #[test]
        fn debug_impl_does_not_leak_the_pem() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed")
                .with_client_credentials("client-id", "client-secret");
            let debug_output = format!("{issuer:?}");
            assert!(
                debug_output.contains("[redacted]"),
                "the Debug impl must redact secrets, got: {debug_output}",
            );
            assert!(
                debug_output.contains("issuer"),
                "the Debug impl should expose the non-secret 'issuer' field, got: {debug_output}",
            );
            assert!(
                debug_output.contains("audience"),
                "the Debug impl should expose the non-secret 'audience' field, got: {debug_output}",
            );
        }

        #[test]
        fn issue_token_sets_exp_to_now_plus_expires_in() {
            let issuer = TokenIssuer::new("https://mcp.example.com", "mcparr")
                .expect("issuer construction should succeed");
            let before = Utc::now().timestamp();
            let token = issuer
                .issue_token("test-client", 3600, json!({}))
                .expect("token issuance should succeed");
            let after = Utc::now().timestamp();

            // Decode without validation to read the exp claim directly.
            let header = jsonwebtoken::decode_header(&token).expect("token header should decode");
            let decoding_key = {
                let jwk: jsonwebtoken::jwk::Jwk =
                    serde_json::from_value(issuer.jwks().get("keys").unwrap()[0].clone())
                        .expect("jwk should parse");
                DecodingKey::from_jwk(&jwk).expect("jwk should produce a decoding key")
            };
            let mut validation = jsonwebtoken::Validation::new(header.alg);
            validation.validate_exp = false;
            validation.validate_aud = false;
            validation.set_issuer(&["https://mcp.example.com"]);
            let data =
                jsonwebtoken::decode::<serde_json::Value>(&token, &decoding_key, &validation)
                    .expect("token should decode for claim inspection");
            let exp = data
                .claims
                .get("exp")
                .and_then(serde_json::Value::as_i64)
                .expect("token should have an exp claim");

            // exp must equal before + 3600 (within the before/after window).
            // The `+ -> *` mutant makes exp = before * 3600, which is billions
            // of years in the future and nowhere near before + 3600.
            assert!(
                (exp - before - 3600).abs() <= (after - before) + 1,
                "exp should be approximately now + 3600 seconds, \
                 got exp={exp}, before={before}, after={after}",
            );
        }
    }
}
