//! Integration tests for the clap-derive-based CLI parsing in `mcparr-bin`.
//!
//! These tests exercise the derive-based `Args` integration: a service struct
//! annotated with `#[derive(Args)]` is augmented into a clap `Command`, the
//! per-service environment-variable prefix is applied at runtime, and the
//! resulting `ServiceArgs` is checked for correct field mapping, defaults,
//! required/optional behaviour, and env-var fallback.

use mcparr_bin::{AuthType, ServiceArgs};
use std::sync::Mutex;

/// Serialise tests that mutate the process environment so they don't race
/// under `cargo test`'s default parallel executor. Every env-var test locks
/// this mutex for its whole body.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Parse an argv vector for a service identified by `prefix` and `auth`,
/// returning the resulting [`ServiceArgs`] (mirrors the production entry
/// point but without `get_matches`'s process-exit behaviour).
fn parse_argv(name: &str, about: &str, prefix: &str, auth: AuthType, argv: &[&str]) -> ServiceArgs {
    mcparr_bin::parse_args_from(name, about, prefix, auth, argv)
}

mod api_key_service {
    use super::*;

    #[test]
    fn parses_required_url_and_api_key_from_flags() {
        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &[
                "lidarr",
                "--url",
                "http://lidarr:8686",
                "--api-key",
                "secret123",
            ],
        );

        assert_eq!(args.url, "http://lidarr:8686");
        assert_eq!(args.credential1, "secret123");
        assert_eq!(args.credential2, "");
        assert_eq!(args.mode, "full");
        assert_eq!(args.transport, "stdio");
    }

    #[test]
    fn reads_url_and_api_key_from_service_prefixed_env_vars() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("LIDARR_URL", "http://env-lidarr:8686");
            std::env::set_var("LIDARR_API_KEY", "envkey");
        }

        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &["lidarr"],
        );

        assert_eq!(args.url, "http://env-lidarr:8686");
        assert_eq!(args.credential1, "envkey");

        unsafe {
            std::env::remove_var("LIDARR_URL");
            std::env::remove_var("LIDARR_API_KEY");
        }
    }

    #[test]
    fn flag_overrides_env_var_for_url() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("LIDARR_URL", "http://env-lidarr:8686");
            std::env::set_var("LIDARR_API_KEY", "envkey");
        }

        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &[
                "lidarr",
                "--url",
                "http://flag-lidarr:9999",
                "--api-key",
                "flagkey",
            ],
        );

        assert_eq!(args.url, "http://flag-lidarr:9999");
        assert_eq!(args.credential1, "flagkey");

        unsafe {
            std::env::remove_var("LIDARR_URL");
            std::env::remove_var("LIDARR_API_KEY");
        }
    }

    #[test]
    fn mode_defaults_to_full_and_transport_defaults_to_stdio() {
        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &["lidarr", "--url", "http://x", "--api-key", "k"],
        );

        assert_eq!(args.mode, "full");
        assert_eq!(args.transport, "stdio");
    }
}

mod username_password_service {
    use super::*;

    #[test]
    fn parses_username_and_password_into_credentials() {
        let args = parse_argv(
            "qbittorrent",
            "BitTorrent client",
            "QBITTORRENT",
            AuthType::UsernamePassword,
            &[
                "qbittorrent",
                "--url",
                "http://qb:8080",
                "--username",
                "admin",
                "--password",
                "adminadmin",
            ],
        );

        assert_eq!(args.url, "http://qb:8080");
        assert_eq!(args.credential1, "admin");
        assert_eq!(args.credential2, "adminadmin");
    }

    #[test]
    fn reads_username_password_from_prefixed_env_vars() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("QBITTORRENT_URL", "http://env-qb:8080");
            std::env::set_var("QBITTORRENT_USERNAME", "envuser");
            std::env::set_var("QBITTORRENT_PASSWORD", "envpass");
        }

        let args = parse_argv(
            "qbittorrent",
            "BitTorrent client",
            "QBITTORRENT",
            AuthType::UsernamePassword,
            &["qbittorrent"],
        );

        assert_eq!(args.url, "http://env-qb:8080");
        assert_eq!(args.credential1, "envuser");
        assert_eq!(args.credential2, "envpass");

        unsafe {
            std::env::remove_var("QBITTORRENT_URL");
            std::env::remove_var("QBITTORRENT_USERNAME");
            std::env::remove_var("QBITTORRENT_PASSWORD");
        }
    }
}

mod optional_fields {
    use super::*;

    #[test]
    fn oauth_and_jwks_fields_are_none_when_omitted() {
        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &["lidarr", "--url", "http://x", "--api-key", "k"],
        );

        assert_eq!(args.oauth_token_url, None);
        assert_eq!(args.oauth_client_id, None);
        assert_eq!(args.oauth_client_secret, None);
        assert_eq!(args.oauth_scope, None);
        assert_eq!(args.jwks_url, None);
        assert_eq!(args.jwt_issuer, None);
        assert_eq!(args.jwt_audience, None);
        assert_eq!(args.bind, None);
        assert_eq!(args.tls_cert, None);
        assert_eq!(args.tls_key, None);
        assert_eq!(args.mcp_token_header, None);
        assert_eq!(args.mcp_token_value, None);
        assert!(!args.oauth_issuer);
    }

    #[test]
    fn parses_optional_transport_and_bind_fields() {
        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &[
                "lidarr",
                "--url",
                "http://x",
                "--api-key",
                "k",
                "--transport",
                "http",
                "--bind",
                "0.0.0.0:3000",
                "--oauth-token-url",
                "https://idp/token",
                "--oauth-client-id",
                "cid",
                "--oauth-client-secret",
                "csec",
                "--oauth-scope",
                "read",
                "--jwks-url",
                "https://idp/jwks",
                "--jwt-issuer",
                "https://idp",
                "--jwt-audience",
                "mcparr",
                "--mcp-token-header",
                "X-MCP-Token",
                "--mcp-token-value",
                "tok",
                "--oauth-issuer",
                "--oauth-issuer-client-id",
                "icid",
                "--oauth-issuer-client-secret",
                "icsec",
            ],
        );

        assert_eq!(args.transport, "http");
        assert_eq!(args.bind.as_deref(), Some("0.0.0.0:3000"));
        assert_eq!(args.oauth_token_url.as_deref(), Some("https://idp/token"));
        assert_eq!(args.oauth_client_id.as_deref(), Some("cid"));
        assert_eq!(args.oauth_client_secret.as_deref(), Some("csec"));
        assert_eq!(args.oauth_scope.as_deref(), Some("read"));
        assert_eq!(args.jwks_url.as_deref(), Some("https://idp/jwks"));
        assert_eq!(args.jwt_issuer.as_deref(), Some("https://idp"));
        assert_eq!(args.jwt_audience.as_deref(), Some("mcparr"));
        assert_eq!(args.mcp_token_header.as_deref(), Some("X-MCP-Token"));
        assert_eq!(args.mcp_token_value.as_deref(), Some("tok"));
        assert!(args.oauth_issuer);
        assert_eq!(args.oauth_issuer_client_id.as_deref(), Some("icid"));
        assert_eq!(args.oauth_issuer_client_secret.as_deref(), Some("icsec"));
    }

    #[test]
    fn oauth_issuer_flag_is_false_when_not_set() {
        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &["lidarr", "--url", "http://x", "--api-key", "k"],
        );
        assert!(!args.oauth_issuer);
    }

    #[test]
    fn mode_can_be_overridden_to_read_only() {
        let args = parse_argv(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &[
                "lidarr",
                "--url",
                "http://x",
                "--api-key",
                "k",
                "--mode",
                "read-only",
            ],
        );
        assert_eq!(args.mode, "read-only");
    }
}

mod env_prefix_isolation {
    use super::*;

    /// A flag for one service prefix must not read another service's env var.
    #[test]
    fn does_not_read_other_service_env_vars() {
        let _guard = ENV_LOCK.lock().unwrap();
        // Remove any LIDARR_* vars that a parallel test may have set, so this
        // test is isolated from sibling env-var tests.
        let lidarr_vars: Vec<String> = std::env::vars()
            .filter(|(k, _)| k.starts_with("LIDARR_"))
            .map(|(k, _)| k)
            .collect();
        for k in &lidarr_vars {
            unsafe {
                std::env::remove_var(k);
            }
        }

        unsafe {
            std::env::set_var("SONARR_URL", "http://sonarr:8989");
            std::env::set_var("SONARR_API_KEY", "sonarrkey");
        }

        // Lidarr has no LIDARR_* env vars set, so this should fail to parse
        // (required url/api-key missing).
        let result = mcparr_bin::try_parse_args_from(
            "lidarr",
            "Music collection manager",
            "LIDARR",
            AuthType::ApiKey,
            &["lidarr"],
        );

        assert!(
            result.is_err(),
            "parsing lidarr without LIDARR_* env vars should fail, got: {result:?}"
        );

        unsafe {
            std::env::remove_var("SONARR_URL");
            std::env::remove_var("SONARR_API_KEY");
        }
    }
}
