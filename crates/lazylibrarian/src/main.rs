//! `LazyLibrarian` MCP server.
//!
//! Book manager. Speaks the Model Context Protocol over stdio, bridging a
//! running `LazyLibrarian` instance's `REST` `API` to MCP tool calls.

use clap::Parser;
#[cfg(feature = "transport-http")]
use mcparr_auth::{AuthProvider, AuthValidation, TokenIssuer};
use mcparr_client::OAuthConfig;
use mcparr_config::{validate_api_key, validate_url};
use mcparr_server::McpServer;
use mcparr_tools::LazyLibrarianTools;
use mcparr_transport::{Transport, TransportConfig, serve};

/// Connection settings for the `LazyLibrarian` `MCP` server.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Base `URL` of the upstream `LazyLibrarian` instance.
    #[arg(long, env = "LAZYLIBRARIAN_URL")]
    url: String,

    /// `API` key for the upstream `LazyLibrarian` instance.
    #[arg(long, env = "LAZYLIBRARIAN_API_KEY")]
    api_key: String,

    /// Access mode: `full` (default), `media-management`, or `read-only`.
    ///
    /// `read-only` allows only query tools. `media-management` allows queries
    /// and media operations but blocks settings changes. `full` allows all
    /// tools including settings.
    #[arg(long, env = "LAZYLIBRARIAN_MODE", default_value = "full")]
    mode: String,

    /// `OAuth2` token endpoint `URL` for upstreams behind an auth proxy.
    #[arg(long, env = "LAZYLIBRARIAN_OAUTH_TOKEN_URL")]
    oauth_token_url: Option<String>,

    /// `OAuth2` client ID.
    #[arg(long, env = "LAZYLIBRARIAN_OAUTH_CLIENT_ID")]
    oauth_client_id: Option<String>,

    /// `OAuth2` client secret.
    #[arg(long, env = "LAZYLIBRARIAN_OAUTH_CLIENT_SECRET")]
    oauth_client_secret: Option<String>,

    /// Optional space-delimited `OAuth2` scope string.
    #[arg(long, env = "LAZYLIBRARIAN_OAUTH_SCOPE")]
    oauth_scope: Option<String>,

    /// `OIDC` `JWKS` endpoint `URL` for client token validation.
    #[arg(long, env = "LAZYLIBRARIAN_JWKS_URL")]
    jwks_url: Option<String>,

    /// Expected `JWT` issuer (`iss` claim).
    #[arg(long, env = "LAZYLIBRARIAN_JWT_ISSUER")]
    jwt_issuer: Option<String>,

    /// Expected `JWT` audience (`aud` claim).
    #[arg(long, env = "LAZYLIBRARIAN_JWT_AUDIENCE")]
    jwt_audience: Option<String>,

    /// Transport: `stdio` (default), `http`, or `https`.
    #[arg(long, env = "LAZYLIBRARIAN_TRANSPORT", default_value = "stdio")]
    transport: String,

    /// Bind address for `HTTP`/`HTTPS` transport (e.g. `127.0.0.1:3000`).
    #[arg(long, env = "LAZYLIBRARIAN_BIND")]
    bind: Option<String>,

    /// Path to the `TLS` certificate file (`PEM`) for `HTTPS` transport.
    #[arg(long, env = "LAZYLIBRARIAN_TLS_CERT")]
    tls_cert: Option<String>,

    /// Path to the `TLS` private key file (`PEM`) for `HTTPS` transport.
    #[arg(long, env = "LAZYLIBRARIAN_TLS_KEY")]
    tls_key: Option<String>,

    /// Static-token auth: header name the caller must supply (e.g.
    /// `X-MCP-Token`). When set, the `initialize` handshake is rejected unless
    /// the caller supplies this header with the matching token value.
    #[arg(long, env = "MCP_TOKEN_HEADER")]
    mcp_token_header: Option<String>,

    /// Static-token auth: the expected token value. Required when
    /// `mcp_token_header` is set.
    #[arg(long, env = "MCP_TOKEN_VALUE")]
    mcp_token_value: Option<String>,

    /// Enable the built-in `OAuth2` `JWT` issuer. When set and the transport
    /// is `HTTP`/`HTTPS`, the server exposes `POST /oauth/token` and
    /// `GET /.well-known/jwks.json` endpoints and registers the issuer as an
    /// authenticator. The issuer `URL` is derived from the bind address.
    #[arg(long, env = "LAZYLIBRARIAN_OAUTH_ISSUER")]
    oauth_issuer: bool,

    /// `Client ID` expected by the built-in `OAuth2` issuer for
    /// `client_credentials` grant requests. Required when
    /// [`oauth_issuer`](Self::oauth_issuer) is set.
    #[arg(long, env = "LAZYLIBRARIAN_OAUTH_ISSUER_CLIENT_ID")]
    oauth_issuer_client_id: Option<String>,

    /// `Client secret` expected by the built-in `OAuth2` issuer for
    /// `client_credentials` grant requests. Required when
    /// [`oauth_issuer`](Self::oauth_issuer) is set.
    #[arg(long, env = "LAZYLIBRARIAN_OAUTH_ISSUER_CLIENT_SECRET")]
    oauth_issuer_client_secret: Option<String>,
}

/// Process entry point.
#[tokio::main]
async fn main() -> miette::Result<()> {
    let args = Args::parse();
    validate_url("LazyLibrarian", "LAZYLIBRARIAN_URL", &args.url)?;
    validate_api_key("LazyLibrarian", "LAZYLIBRARIAN_API_KEY", &args.api_key)?;

    let mut tools = LazyLibrarianTools::new(args.url, args.api_key);
    if let (Some(token_url), Some(client_id), Some(client_secret)) = (
        args.oauth_token_url,
        args.oauth_client_id,
        args.oauth_client_secret,
    ) {
        tools = tools.with_oauth(OAuthConfig {
            token_url,
            client_id,
            client_secret,
            scope: args.oauth_scope,
        });
    }

    #[cfg_attr(not(feature = "transport-http"), allow(unused_mut))]
    let mut server_builder = match args.mode.as_str() {
        "read-only" | "readonly" => {
            McpServer::new_read_only("lazylibrarian", env!("CARGO_PKG_VERSION"), tools)
        }
        "media-management" | "media" => {
            McpServer::new_media_management("lazylibrarian", env!("CARGO_PKG_VERSION"), tools)
        }
        _ => McpServer::new("lazylibrarian", env!("CARGO_PKG_VERSION"), tools),
    };

    // Authentication is only meaningful for HTTP/HTTPS transports. On stdio,
    // the OS already controls access via process ownership, and requiring
    // credentials would risk exposing them with no security benefit.
    // See docs/references/security-review.md item #3.
    #[cfg(feature = "transport-http")]
    let is_http = matches!(args.transport.as_str(), "http" | "https");

    #[cfg(feature = "transport-http")]
    if is_http {
        if let (Some(jwks_url), Some(issuer), Some(audience)) =
            (args.jwks_url, args.jwt_issuer, args.jwt_audience)
        {
            server_builder = server_builder.with_auth(AuthProvider::new(
                jwks_url,
                AuthValidation { issuer, audience },
            ));
        }

        if let (Some(header), Some(value)) = (args.mcp_token_header, args.mcp_token_value) {
            server_builder = server_builder
                .with_authenticator(mcparr_auth::StaticTokenAuthenticator::new(header, value));
        }
    }

    #[cfg(feature = "transport-http")]
    let bind = match args.transport.as_str() {
        "http" => args.bind.unwrap_or_else(|| "127.0.0.1:0".to_string()),
        "https" => args.bind.unwrap_or_else(|| "0.0.0.0:8443".to_string()),
        _ => String::new(),
    };

    let transport = match args.transport.as_str() {
        #[cfg(feature = "transport-http")]
        "http" => Transport::Http { bind: bind.clone() },
        #[cfg(feature = "transport-tls")]
        "https" => {
            let cert = args
                .tls_cert
                .ok_or_else(|| miette::miette!("--tls-cert is required for HTTPS transport"))?;
            let key = args
                .tls_key
                .ok_or_else(|| miette::miette!("--tls-key is required for HTTPS transport"))?;
            Transport::Https {
                bind: bind.clone(),
                cert,
                key,
            }
        }
        _ => Transport::Stdio,
    };

    #[cfg(feature = "transport-http")]
    let oauth = if args.oauth_issuer
        && matches!(transport, Transport::Http { .. } | Transport::Https { .. })
    {
        let client_id = args.oauth_issuer_client_id.ok_or_else(|| {
            miette::miette!("--oauth-issuer-client-id is required when --oauth-issuer is set")
        })?;
        let client_secret = args.oauth_issuer_client_secret.ok_or_else(|| {
            miette::miette!("--oauth-issuer-client-secret is required when --oauth-issuer is set")
        })?;

        let scheme = if matches!(transport, Transport::Https { .. }) {
            "https"
        } else {
            "http"
        };
        let issuer_url = format!("{scheme}://{bind}");
        let issuer = TokenIssuer::new(issuer_url, "lazylibrarian")
            .map_err(|err| miette::miette!("failed to create OAuth2 JWT issuer: {err}"))?
            .with_client_credentials(client_id, client_secret);
        server_builder = server_builder.with_authenticator(issuer.clone());
        Some(issuer)
    } else {
        None
    };

    #[cfg(not(feature = "transport-http"))]
    let _ = (&args.transport, &args.bind, &args.tls_cert, &args.tls_key);

    #[cfg(feature = "transport-http")]
    serve(
        server_builder,
        TransportConfig {
            transport,
            oauth,
        },
    )
    .await?;
    #[cfg(not(feature = "transport-http"))]
    serve(server_builder, TransportConfig::new(transport)).await?;
    Ok(())
}
