//! Error type for transport failures.

use miette::Diagnostic;
use thiserror::Error;

/// Errors raised while starting or serving a transport.
#[derive(Debug, Error, Diagnostic)]
pub enum TransportError {
    /// The `TCP` listener could not be bound to the requested address.
    #[cfg(feature = "http")]
    #[error("failed to bind to {addr}: {err}")]
    #[diagnostic(
        code(mcparr::transport::bind),
        help("check that the address is not already in use and the port is available")
    )]
    Bind {
        /// The bind address that failed.
        addr: String,
        /// The underlying `IO` error.
        err: String,
    },

    /// A `TLS` certificate file could not be read or parsed.
    #[cfg(feature = "tls")]
    #[error("failed to load TLS certificate from {path}: {err}")]
    #[diagnostic(
        code(mcparr::transport::tls_cert),
        help("ensure the file is a valid PEM-encoded certificate")
    )]
    TlsCert {
        /// Path to the certificate file.
        path: String,
        /// The underlying error.
        err: String,
    },

    /// A `TLS` private key file could not be read or parsed.
    #[cfg(feature = "tls")]
    #[error("failed to load TLS private key from {path}: {err}")]
    #[diagnostic(
        code(mcparr::transport::tls_key),
        help("ensure the file is a valid PEM-encoded private key matching the certificate")
    )]
    TlsKey {
        /// Path to the key file.
        path: String,
        /// The underlying error.
        err: String,
    },

    /// The `MCP` server failed during the `stdio` handshake.
    #[error("MCP server error: {0}")]
    #[diagnostic(
        code(mcparr::transport::server),
        help("check the server logs for details on the initialization failure")
    )]
    Server(String),
}
