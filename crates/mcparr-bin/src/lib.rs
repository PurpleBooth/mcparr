//! Shared binary framework for `mcparr` `MCP` service servers.
//!
//! All 14 service binaries (`lidarr`, `sonarr`, `radarr`, …) share identical
//! startup logic: parse CLI arguments, validate the upstream `URL` and `API`
//! key, construct a tool handler, wrap it in an [`McpServer`], optionally add
//! authenticators, and serve over the chosen transport. The only per-service
//! variation is a handful of strings (service name, description) and the tool
//! handler type.
//!
//! This crate eliminates that duplication. A service binary becomes a thin
//! entry point that defines a [`ServiceConfig`] and a tool-factory closure,
//! then calls [`run_service`]. The factory receives the parsed connection
//! arguments and returns a tool handler implementing
//! [`ToolHandler`] + [`OAuthCapable`].

mod cli;
mod cli_derive;

pub use cli::ServiceArgs;
pub use cli_derive::{parse_args_from, try_parse_args_from};

use mcparr_auth::{AuthProvider, AuthValidation, TokenIssuer};
use mcparr_client::OAuthConfig;
use mcparr_config::{validate_api_key, validate_url};
use mcparr_server::{AccessMode, McpServer, OAuthCapable, ToolHandler};
use mcparr_transport::{Transport, TransportConfig, serve};

/// Per-service configuration consumed by [`run_service`].
#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Machine-readable service name (e.g. `"lidarr"`) — used in server
    /// identification, the `OAuth2` issuer, and `CLI` error messages.
    pub name: &'static str,
    /// Human-readable display name (e.g. `"Lidarr"`) — used in diagnostics.
    pub display_name: &'static str,
    /// Environment-variable prefix (e.g. `"LIDARR"`) — used to derive
    /// `LIDARR_URL`, `LIDARR_API_KEY`, etc.
    pub env_prefix: &'static str,
    /// Short description shown in the `--help` output.
    pub description: &'static str,
    /// The credential style this service expects.
    pub auth: AuthType,
}

/// How a service authenticates to its upstream instance.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AuthType {
    /// Single API key (e.g. `LIDARR_API_KEY`).
    #[default]
    ApiKey,
    /// Username + password pair (e.g. `QBITTORRENT_USERNAME` /
    /// `QBITTORRENT_PASSWORD`).
    UsernamePassword,
}

impl ServiceConfig {
    /// Create a new service configuration.
    ///
    /// `name` is the machine-readable identifier (e.g. `"lidarr"`),
    /// `display_name` is the human-readable form (e.g. `"Lidarr"`), and
    /// `env_prefix` is the prefix for environment variables (e.g. `"LIDARR"`).
    #[must_use]
    pub const fn new(
        name: &'static str,
        display_name: &'static str,
        env_prefix: &'static str,
    ) -> Self {
        Self {
            name,
            display_name,
            env_prefix,
            description: "",
            auth: AuthType::ApiKey,
        }
    }

    /// Set the short description shown in `--help`.
    #[must_use]
    pub const fn description(mut self, description: &'static str) -> Self {
        self.description = description;
        self
    }

    /// Set the credential style the upstream service expects.
    #[must_use]
    pub const fn auth(mut self, auth: AuthType) -> Self {
        self.auth = auth;
        self
    }
}

/// Run an `MCP` service binary end-to-end.
///
/// Parses CLI arguments (with `env_prefix`-derived environment variables),
/// validates the upstream connection, builds a tool handler via
/// `tool_factory`, wraps it in an [`McpServer`] with the requested access
/// mode and authenticators, and serves over the chosen transport.
///
/// `tool_factory` receives the parsed [`ServiceArgs`] (which include the
/// upstream URL and credentials) and must return a value implementing
/// [`ToolHandler`] + [`OAuthCapable`]. The binary decides how to construct
/// the tool from the connection settings.
///
/// # Errors
///
/// Returns a `miette` diagnostic if the upstream `URL` or credentials are
/// invalid, required `TLS` / `OAuth2` options are missing, or the transport
/// fails to bind or serve.
///
/// # Panics
///
/// This function does not panic. `clap` may exit the process directly on
/// invalid CLI input before this function's body runs.
pub async fn run_service<H, F>(config: ServiceConfig, tool_factory: F) -> miette::Result<()>
where
    H: ToolHandler + OAuthCapable + Clone,
    F: FnOnce(&ServiceArgs) -> H,
{
    let args = cli_derive::parse(
        config.name,
        config.description,
        config.env_prefix,
        config.auth,
    );

    let url_env = format!("{}_URL", config.env_prefix);
    validate_url(config.display_name, &url_env, &args.url)?;

    let cred1_env = match config.auth {
        AuthType::ApiKey => format!("{}_API_KEY", config.env_prefix),
        AuthType::UsernamePassword => format!("{}_USERNAME", config.env_prefix),
    };
    validate_api_key(config.display_name, &cred1_env, &args.credential1)?;

    if config.auth == AuthType::UsernamePassword {
        let password_env = format!("{}_PASSWORD", config.env_prefix);
        validate_api_key(config.display_name, &password_env, &args.credential2)?;
    }

    let tools = tool_factory(&args);
    let tools = if let (Some(token_url), Some(client_id), Some(client_secret)) = (
        args.oauth_token_url.clone(),
        args.oauth_client_id.clone(),
        args.oauth_client_secret.clone(),
    ) {
        tools.with_oauth(OAuthConfig {
            token_url,
            client_id,
            client_secret,
            scope: args.oauth_scope.clone(),
        })
    } else {
        tools
    };

    let mut server_builder = build_server_with_auth(config.name, tools, &args.mode, &args)?;

    let transport = resolve_transport(&args)?;
    let oauth = resolve_oauth_issuer(config.name, &args, &transport, &mut server_builder);

    serve(server_builder, TransportConfig { transport, oauth }).await?;
    Ok(())
}

/// Build the `McpServer` with the requested access mode and attach
/// authenticators (only for `HTTP`/`HTTPS` transports).
fn build_server_with_auth<H>(
    name: &'static str,
    tools: H,
    mode: &str,
    args: &ServiceArgs,
) -> miette::Result<McpServer<H>>
where
    H: ToolHandler + OAuthCapable + Clone,
{
    let parsed_mode: AccessMode =
        mode.parse()
            .map_err(|err: mcparr_server::AccessModeParseError| {
                miette::miette!(
                    "invalid access mode '{}': expected one of: read-only, media-management, full",
                    err.input
                )
            })?;

    let mut builder = McpServer::new_with_mode(name, env!("CARGO_PKG_VERSION"), tools, parsed_mode);

    // Authentication is only meaningful for HTTP/HTTPS transports. On stdio,
    // the OS already controls access via process ownership, and requiring
    // credentials would risk exposing them with no security benefit.
    let is_http = matches!(args.transport.as_str(), "http" | "https");

    if is_http {
        if let (Some(jwks_url), Some(issuer), Some(audience)) = (
            args.jwks_url.clone(),
            args.jwt_issuer.clone(),
            args.jwt_audience.clone(),
        ) {
            builder = builder.with_auth(AuthProvider::new(
                jwks_url,
                AuthValidation { issuer, audience },
            ));
        }

        if let (Some(header), Some(value)) =
            (args.mcp_token_header.clone(), args.mcp_token_value.clone())
        {
            builder = builder
                .with_authenticator(mcparr_auth::StaticTokenAuthenticator::new(header, value));
        }
    }

    Ok(builder)
}

/// Resolve the [`Transport`] from parsed args, validating required `TLS`
/// options.
fn resolve_transport(args: &ServiceArgs) -> miette::Result<Transport> {
    let bind = match args.transport.as_str() {
        "http" => args
            .bind
            .clone()
            .unwrap_or_else(|| "127.0.0.1:0".to_string()),
        "https" => args
            .bind
            .clone()
            .unwrap_or_else(|| "0.0.0.0:8443".to_string()),
        _ => String::new(),
    };

    match args.transport.as_str() {
        "http" => Ok(Transport::Http { bind }),
        "https" => {
            let cert = args
                .tls_cert
                .clone()
                .ok_or_else(|| miette::miette!("--tls-cert is required for HTTPS transport"))?;
            let key = args
                .tls_key
                .clone()
                .ok_or_else(|| miette::miette!("--tls-key is required for HTTPS transport"))?;
            Ok(Transport::Https { bind, cert, key })
        }
        _ => Ok(Transport::Stdio),
    }
}

/// Optionally create a `TokenIssuer` for the built-in `OAuth2` `JWT` issuer
/// endpoint and register it as an authenticator on the server.
fn resolve_oauth_issuer<H>(
    service_name: &'static str,
    args: &ServiceArgs,
    transport: &Transport,
    server_builder: &mut McpServer<H>,
) -> Option<TokenIssuer>
where
    H: ToolHandler + Clone,
{
    if !args.oauth_issuer || !matches!(transport, Transport::Http { .. } | Transport::Https { .. })
    {
        return None;
    }

    let client_id = args.oauth_issuer_client_id.clone()?;
    let client_secret = args.oauth_issuer_client_secret.clone()?;

    let (scheme, bind) = match transport {
        Transport::Https { bind, .. } => ("https", bind.as_str()),
        Transport::Http { bind } => ("http", bind.as_str()),
        Transport::Stdio => return None,
    };
    let issuer_url = format!("{scheme}://{bind}");
    let issuer = TokenIssuer::new(issuer_url, service_name).ok()?;
    let issuer = issuer.with_client_credentials(client_id, client_secret);
    *server_builder = server_builder.clone().with_authenticator(issuer.clone());
    Some(issuer)
}
