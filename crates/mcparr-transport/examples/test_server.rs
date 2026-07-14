//! Example binary used by the transport integration tests.
//!
//! Starts an `MCP` server backed by `mcparr-mock` over the transport selected
//! by the `MCPARR_TRANSPORT` environment variable (`stdio`, `http`, or `https`).
//!
//! Configuration via environment variables:
//! - `MCPARR_TRANSPORT` — `stdio` (default), `http`, or `https`
//! - `MCPARR_BIND` — bind address for `http`/`https` (default `127.0.0.1:0`)
//! - `MCPARR_TLS_CERT` / `MCPARR_TLS_KEY` — `PEM` paths for `https`
//! - `MCPARR_TOKEN_HEADER` / `MCPARR_TOKEN_VALUE` — static-token auth
//! - `MCPARR_OAUTH` — if set, attach an ephemeral `JWT` issuer

use mcparr_mock::MockServer;
use mcparr_server::McpServer;
use mcparr_tools::SabnzbdTools;
use mcparr_transport::{Transport, TransportConfig, serve};

const API_KEY: &str = "test-api-key";

#[tokio::main]
async fn main() -> miette::Result<()> {
    // The mock server lives for the entire process lifetime. Leaking it is
    // intentional: the process exits when the transport shuts down.
    let mock = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let base_url = mock.base_url();
    let mock_boxed: Box<MockServer> = Box::new(mock);
    std::mem::forget(mock_boxed);

    let tools = SabnzbdTools::new(base_url, API_KEY);
    let mut server = McpServer::new("test-server", "0.1.0", tools);

    // Static token auth (optional).
    if let (Ok(header), Ok(value)) = (
        std::env::var("MCPARR_TOKEN_HEADER"),
        std::env::var("MCPARR_TOKEN_VALUE"),
    ) {
        server = server.with_authenticator(
            mcparr_auth::StaticTokenAuthenticator::new(header, value),
        );
    }

    // OAuth issuer (optional).
    #[cfg(feature = "http")]
    let oauth = if std::env::var("MCPARR_OAUTH").is_ok() {
        let issuer = mcparr_auth::TokenIssuer::new("https://mcp.test", "mcparr")
            .expect("token issuer should construct");
        let cloned = issuer.clone();
        server = server.with_authenticator(issuer);
        Some(cloned)
    } else {
        None
    };
    #[cfg(not(feature = "http"))]
    let oauth: Option<std::convert::Infallible> = None;

    let transport = match std::env::var("MCPARR_TRANSPORT")
        .unwrap_or_else(|_| "stdio".to_string())
        .as_str()
    {
        #[cfg(feature = "http")]
        "http" => Transport::Http {
            bind: std::env::var("MCPARR_BIND").unwrap_or_else(|_| "127.0.0.1:0".to_string()),
        },
        #[cfg(feature = "tls")]
        "https" => Transport::Https {
            bind: std::env::var("MCPARR_BIND").unwrap_or_else(|_| "127.0.0.1:0".to_string()),
            cert: std::env::var("MCPARR_TLS_CERT").expect("MCPARR_TLS_CERT required for https"),
            key: std::env::var("MCPARR_TLS_KEY").expect("MCPARR_TLS_KEY required for https"),
        },
        _ => Transport::Stdio,
    };

    #[cfg(feature = "http")]
    {
        let config = TransportConfig { transport, oauth };
        serve(server, config).await?;
    }
    #[cfg(not(feature = "http"))]
    {
        let _ = oauth;
        serve(server, TransportConfig::new(transport)).await?;
    }
    Ok(())
}
