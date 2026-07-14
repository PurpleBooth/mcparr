//! Shared configuration validation for the `mcparr` `MCP` server family.
//!
//! Each server binary parses its own `clap` arguments (service-specific
//! environment-variable names) and then hands the connection settings here for
//! validation. Failures are reported as `miette` diagnostics, each carrying a
//! suggested fix so the operator knows exactly how to resolve the problem.

use miette::Diagnostic;
use thiserror::Error;

/// Errors raised while validating the connection settings for an `mcparr`
/// `MCP` server.
#[derive(Debug, Error, Diagnostic)]
pub enum ConfigError {
    /// The upstream `URL` did not begin with an `HTTP(S)` scheme.
    #[error("{service}: upstream URL is not valid HTTP(S): {url}")]
    #[diagnostic(
        code(mcparr::config::invalid_url),
        help("set {env_var} (or pass --url) to a value beginning with http:// or https://")
    )]
    InvalidUrl {
        /// Human-readable name of the service whose upstream `URL` was rejected.
        service: String,
        /// Environment variable the rejected value was read from.
        env_var: String,
        /// The rejected `URL` value.
        url: String,
    },

    /// The upstream `API` key was blank.
    #[error("{service}: upstream API key is empty")]
    #[diagnostic(
        code(mcparr::config::missing_api_key),
        help("set {env_var} (or pass --api-key) to a non-blank value")
    )]
    MissingApiKey {
        /// Human-readable name of the service whose `API` key was rejected.
        service: String,
        /// Environment variable the rejected value was read from.
        env_var: String,
    },
}

/// Validate that `url` is a plausible `HTTP(S)` upstream address.
///
/// `service` is the human-readable service name used in the diagnostic;
/// `env_var` is the environment variable name included in the suggested fix.
///
/// # Errors
///
/// Returns [`ConfigError::InvalidUrl`] when `url` lacks an `http://` or
/// `https://` scheme.
pub fn validate_url(service: &str, env_var: &str, url: &str) -> Result<(), ConfigError> {
    let is_http = url.starts_with("http://") || url.starts_with("https://");
    if is_http {
        Ok(())
    } else {
        Err(ConfigError::InvalidUrl {
            service: service.to_string(),
            env_var: env_var.to_string(),
            url: url.to_string(),
        })
    }
}

/// Validate that `api_key` contains a non-blank value.
///
/// `service` is the human-readable service name used in the diagnostic;
/// `env_var` is the environment variable name included in the suggested fix.
///
/// # Errors
///
/// Returns [`ConfigError::MissingApiKey`] when `api_key` is empty or only
/// whitespace.
pub fn validate_api_key(service: &str, env_var: &str, api_key: &str) -> Result<(), ConfigError> {
    if api_key.trim().is_empty() {
        Err(ConfigError::MissingApiKey {
            service: service.to_string(),
            env_var: env_var.to_string(),
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{ConfigError, validate_api_key, validate_url};

    mod validate_url {
        use super::{ConfigError, validate_url};

        #[test]
        fn accepts_an_http_url() {
            let result = validate_url("Lidarr", "LIDARR_URL", "http://lidarr:8686");
            assert!(
                result.is_ok(),
                "an http:// URL should validate, got {result:?}"
            );
        }

        #[test]
        fn accepts_an_https_url() {
            let result = validate_url("Lidarr", "LIDARR_URL", "https://lidarr.example");
            assert!(
                result.is_ok(),
                "an https:// URL should validate, got {result:?}"
            );
        }

        #[test]
        fn rejects_a_schemeless_url() {
            let error = validate_url("Lidarr", "LIDARR_URL", "lidarr:8686")
                .expect_err("a schemeless URL should be rejected");
            assert!(
                matches!(error, ConfigError::InvalidUrl { .. }),
                "expected InvalidUrl, got {error:?}",
            );
        }

        #[test]
        fn rejects_a_non_http_scheme() {
            let error = validate_url("Lidarr", "LIDARR_URL", "ftp://lidarr")
                .expect_err("an FTP URL should be rejected");
            assert!(
                matches!(error, ConfigError::InvalidUrl { .. }),
                "expected InvalidUrl, got {error:?}",
            );
        }
    }

    mod validate_api_key {
        use super::{ConfigError, validate_api_key};

        #[test]
        fn accepts_a_non_empty_api_key() {
            let result = validate_api_key("Lidarr", "LIDARR_API_KEY", "secret");
            assert!(
                result.is_ok(),
                "a non-empty API key should validate, got {result:?}"
            );
        }

        #[test]
        fn rejects_an_empty_api_key() {
            let error = validate_api_key("Lidarr", "LIDARR_API_KEY", "")
                .expect_err("an empty API key should be rejected");
            assert!(
                matches!(error, ConfigError::MissingApiKey { .. }),
                "expected MissingApiKey, got {error:?}",
            );
        }

        #[test]
        fn rejects_a_whitespace_only_api_key() {
            let error = validate_api_key("Lidarr", "LIDARR_API_KEY", "   ")
                .expect_err("a whitespace-only API key should be rejected");
            assert!(
                matches!(error, ConfigError::MissingApiKey { .. }),
                "expected MissingApiKey, got {error:?}",
            );
        }
    }
}
