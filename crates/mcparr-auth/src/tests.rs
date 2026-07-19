//! Integration tests for the `mcparr-auth` crate.
//!
//! These tests generate a real `RSA` key pair, publish the public key as a
//! `JWKS` endpoint via the in-process mock server, sign `JWT`s with the private
//! key, and verify that [`AuthProvider`] accepts valid tokens and rejects
//! expired, wrong-issuer, and wrong-audience tokens.

use base64::Engine;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use rsa::RsaPrivateKey;
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use rsa::traits::PublicKeyParts;
use serde_json::{Value, json};

use crate::{AuthError, AuthProvider, AuthValidation, SsrfConfig};

/// The `API` key for the mock server (unused, but required by `MockServer`).
const MOCK_API_KEY: &str = "unused";

/// Build an [`AuthProvider`] whose `SSRF` guard allows the loopback addresses
/// used by the in-process mock server.
fn provider(jwks_url: impl Into<String>, config: AuthValidation) -> AuthProvider {
    let ssrf = SsrfConfig::new()
        .allow_host("localhost")
        .allow_host("127.0.0.1");
    AuthProvider::with_ssrf_config(jwks_url, config, ssrf)
}

/// A test `RSA` key pair with its `JWK` representation and encoding key.
struct TestKey {
    /// The `JWK` public key (for the `JWKS` endpoint).
    jwk: Value,
    /// The encoding key (for signing `JWT`s).
    encoding_key: EncodingKey,
    /// Key ID.
    kid: String,
}

/// Generate an `RSA` key pair and derive the `JWK` public key and encoding key.
fn generate_test_key() -> TestKey {
    let mut rng = rand::rngs::OsRng;
    let private_key =
        RsaPrivateKey::new(&mut rng, 2048).expect("RSA key generation should succeed");

    let der = private_key
        .to_pkcs8_der()
        .expect("PKCS8 encoding should succeed");

    let pem = der
        .to_pem("PRIVATE KEY", LineEnding::LF)
        .expect("PEM encoding should succeed");

    let encoding_key = EncodingKey::from_rsa_pem(pem.as_bytes())
        .expect("encoding key from RSA PEM should succeed");

    // Build the JWK from the RSA public key components manually
    let n = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(private_key.n().to_bytes_be());
    let e = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(private_key.e().to_bytes_be());

    let kid = "test-key-1".to_string();
    let jwk = json!({
        "kty": "RSA",
        "use": "sig",
        "alg": "RS256",
        "kid": kid,
        "n": n,
        "e": e,
    });

    TestKey {
        jwk,
        encoding_key,
        kid,
    }
}

/// Create a `JWT` signed with the test key.
fn make_token(key: &TestKey, iss: &str, aud: &str, exp: i64) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(key.kid.clone());

    let claims = json!({
        "iss": iss,
        "aud": aud,
        "exp": exp,
        "sub": "test-user",
    });

    jsonwebtoken::encode(&header, &claims, &key.encoding_key)
        .expect("token encoding should succeed")
}

/// Future timestamp: now + `seconds`.
fn future(seconds: i64) -> i64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    i64::try_from(now).unwrap_or(0) + seconds
}

/// Past timestamp: now - `seconds`.
fn past(seconds: i64) -> i64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    i64::try_from(now).unwrap_or(0) - seconds
}

mod validate {
    use super::*;

    #[tokio::test]
    async fn accepts_a_valid_token() {
        let key = generate_test_key();
        let jwks = json!({"keys": [key.jwk.clone()]});
        let server = mcparr_dev_mock::MockServer::start_with_jwks(MOCK_API_KEY, &jwks)
            .await
            .expect("mock server should start");

        let provider = provider(
            format!("{}/jwks", server.base_url()),
            AuthValidation {
                issuer: "https://idp.example.com".to_string(),
                audience: "mcparr".to_string(),
            },
        );

        let token = make_token(&key, "https://idp.example.com", "mcparr", future(3600));
        let result = provider.validate(&token).await;
        assert!(
            result.is_ok(),
            "a valid token should be accepted, got error: {:?}",
            result.err(),
        );
    }

    #[tokio::test]
    async fn rejects_an_expired_token() {
        let key = generate_test_key();
        let jwks = json!({"keys": [key.jwk.clone()]});
        let server = mcparr_dev_mock::MockServer::start_with_jwks(MOCK_API_KEY, &jwks)
            .await
            .expect("mock server should start");

        let provider = provider(
            format!("{}/jwks", server.base_url()),
            AuthValidation {
                issuer: "https://idp.example.com".to_string(),
                audience: "mcparr".to_string(),
            },
        );

        let token = make_token(&key, "https://idp.example.com", "mcparr", past(120));
        let error = provider
            .validate(&token)
            .await
            .expect_err("an expired token should be rejected");
        assert!(
            matches!(error, AuthError::Expired),
            "expected Expired for an expired token, got {error:?}",
        );
    }

    #[tokio::test]
    async fn rejects_a_wrong_issuer() {
        let key = generate_test_key();
        let jwks = json!({"keys": [key.jwk.clone()]});
        let server = mcparr_dev_mock::MockServer::start_with_jwks(MOCK_API_KEY, &jwks)
            .await
            .expect("mock server should start");

        let provider = provider(
            format!("{}/jwks", server.base_url()),
            AuthValidation {
                issuer: "https://idp.example.com".to_string(),
                audience: "mcparr".to_string(),
            },
        );

        let token = make_token(
            &key,
            "https://wrong-idp.example.com",
            "mcparr",
            future(3600),
        );
        let error = provider
            .validate(&token)
            .await
            .expect_err("a token with wrong issuer should be rejected");
        assert!(
            matches!(error, AuthError::IssuerMismatch { .. }),
            "expected IssuerMismatch for a wrong issuer, got {error:?}",
        );
    }

    #[tokio::test]
    async fn rejects_a_wrong_audience() {
        let key = generate_test_key();
        let jwks = json!({"keys": [key.jwk.clone()]});
        let server = mcparr_dev_mock::MockServer::start_with_jwks(MOCK_API_KEY, &jwks)
            .await
            .expect("mock server should start");

        let provider = provider(
            format!("{}/jwks", server.base_url()),
            AuthValidation {
                issuer: "https://idp.example.com".to_string(),
                audience: "mcparr".to_string(),
            },
        );

        let token = make_token(
            &key,
            "https://idp.example.com",
            "wrong-audience",
            future(3600),
        );
        let error = provider
            .validate(&token)
            .await
            .expect_err("a token with wrong audience should be rejected");
        assert!(
            matches!(error, AuthError::AudienceMismatch { .. }),
            "expected AudienceMismatch for a wrong audience, got {error:?}",
        );
    }

    #[tokio::test]
    async fn rejects_a_malformed_token() {
        let provider = provider(
            "http://localhost:0/jwks",
            AuthValidation {
                issuer: "https://idp.example.com".to_string(),
                audience: "mcparr".to_string(),
            },
        );

        let error = provider
            .validate("not-a-jwt")
            .await
            .expect_err("a malformed token should produce an error");
        assert!(
            matches!(error, AuthError::InvalidFormat(_)),
            "expected InvalidFormat for a malformed token, got {error:?}",
        );
    }

    #[tokio::test]
    async fn rejects_a_token_with_unknown_kid() {
        let key = generate_test_key();
        let jwks = json!({"keys": [key.jwk.clone()]});
        let server = mcparr_dev_mock::MockServer::start_with_jwks(MOCK_API_KEY, &jwks)
            .await
            .expect("mock server should start");

        let provider = provider(
            format!("{}/jwks", server.base_url()),
            AuthValidation {
                issuer: "https://idp.example.com".to_string(),
                audience: "mcparr".to_string(),
            },
        );

        // Sign with the right key but use a different kid in the header
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some("nonexistent-kid".to_string());
        let claims = json!({
            "iss": "https://idp.example.com",
            "aud": "mcparr",
            "exp": future(3600),
        });
        let token = jsonwebtoken::encode(&header, &claims, &key.encoding_key)
            .expect("token encoding should succeed");

        let error = provider
            .validate(&token)
            .await
            .expect_err("a token with an unknown kid should be rejected");
        assert!(
            matches!(error, AuthError::KeyNotFound { .. }),
            "expected KeyNotFound for an unknown kid, got {error:?}",
        );
    }
}
