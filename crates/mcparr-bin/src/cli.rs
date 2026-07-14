//! Command-line argument parsing for `mcparr` service binaries.
//!
//! All service binaries share the same set of CLI arguments; only the
//! environment-variable prefix differs (e.g. `LIDARR_URL` vs `SONARR_URL`).
//! This module builds the `clap` [`Command`] dynamically from the service
//! prefix and credential type, producing typed [`ServiceArgs`].

use crate::AuthType;
use clap::{Arg, ArgAction, ArgMatches, Command};

/// Parsed command-line arguments shared by all `mcparr` service binaries.
///
/// For `AuthType::ApiKey` services, `credential1` holds the API key and
/// `credential2` is unused. For `AuthType::UsernamePassword` services,
/// `credential1` is the username and `credential2` is the password.
pub struct ServiceArgs {
    /// Base URL of the upstream instance.
    pub url: String,
    /// Primary credential: API key (for `ApiKey` auth) or username (for
    /// `UsernamePassword` auth).
    pub credential1: String,
    /// Secondary credential: password (for `UsernamePassword` auth).
    /// Unused for `ApiKey` auth.
    pub credential2: String,
    /// Access mode: `full`, `media-management`, or `read-only`.
    pub mode: String,
    /// `OAuth2` token endpoint URL for upstreams behind an auth proxy.
    pub oauth_token_url: Option<String>,
    /// `OAuth2` client ID.
    pub oauth_client_id: Option<String>,
    /// `OAuth2` client secret.
    pub oauth_client_secret: Option<String>,
    /// Optional space-delimited `OAuth2` scope string.
    pub oauth_scope: Option<String>,
    /// `OIDC` `JWKS` endpoint URL for client token validation.
    pub jwks_url: Option<String>,
    /// Expected `JWT` issuer (`iss` claim).
    pub jwt_issuer: Option<String>,
    /// Expected `JWT` audience (`aud` claim).
    pub jwt_audience: Option<String>,
    /// Transport: `stdio`, `http`, or `https`.
    pub transport: String,
    /// Bind address for `HTTP`/`HTTPS` transport.
    pub bind: Option<String>,
    /// Path to the `TLS` certificate file (`PEM`).
    pub tls_cert: Option<String>,
    /// Path to the `TLS` private key file (`PEM`).
    pub tls_key: Option<String>,
    /// Static-token auth: header name the caller must supply.
    pub mcp_token_header: Option<String>,
    /// Static-token auth: the expected token value.
    pub mcp_token_value: Option<String>,
    /// Whether the built-in `OAuth2` `JWT` issuer is enabled.
    pub oauth_issuer: bool,
    /// Client ID expected by the built-in `OAuth2` issuer.
    pub oauth_issuer_client_id: Option<String>,
    /// Client secret expected by the built-in `OAuth2` issuer.
    pub oauth_issuer_client_secret: Option<String>,
}

const MODE_HELP: &str = concat!(
    "Access mode: `full` (default), `media-management`, or `read-only`.\n",
    "\n",
    "`read-only` allows only query tools. `media-management` allows queries\n",
    "and media operations but blocks settings changes. `full` allows all\n",
    "tools including settings.",
);

/// Build the clap [`Command`] for a service, using `prefix` to derive
/// environment-variable names (e.g. `LIDARR_URL`).
fn build_command(name: &'static str, about: &'static str, prefix: &str, auth: AuthType) -> Command {
    let cmd = Command::new(name)
        .version(env!("CARGO_PKG_VERSION"))
        .about(about)
        .arg(
            text_arg("url", format!("{prefix}_URL"))
                .required(true)
                .help("Base URL of the upstream instance"),
        );

    let cmd = add_credential_args(cmd, prefix, auth)
        .arg(
            text_arg("mode", format!("{prefix}_MODE"))
                .default_value("full")
                .long_help(MODE_HELP),
        );

    add_oauth_client_args(cmd, prefix)
}

/// Add credential arguments to a [`Command`] based on the [`AuthType`].
fn add_credential_args(cmd: Command, prefix: &str, auth: AuthType) -> Command {
    match auth {
        AuthType::ApiKey => cmd.arg(
            text_arg("api-key", format!("{prefix}_API_KEY"))
                .required(true)
                .help("API key for the upstream instance"),
        ),
        AuthType::UsernamePassword => cmd
            .arg(
                text_arg("username", format!("{prefix}_USERNAME"))
                    .required(true)
                    .help("Username for the upstream instance"),
            )
            .arg(
                text_arg("password", format!("{prefix}_PASSWORD"))
                    .required(true)
                    .help("Password for the upstream instance"),
            ),
    }
}

/// Add `OAuth2` client, `JWKS`/`JWT`, transport, static-token, and `OAuth2` issuer args.
fn add_oauth_client_args(cmd: Command, prefix: &str) -> Command {
    let cmd = cmd
        .arg(
            text_arg("oauth-token-url", format!("{prefix}_OAUTH_TOKEN_URL"))
                .help("OAuth2 token endpoint URL for upstreams behind an auth proxy"),
        )
        .arg(
            text_arg("oauth-client-id", format!("{prefix}_OAUTH_CLIENT_ID"))
                .help("OAuth2 client ID"),
        )
        .arg(
            text_arg("oauth-client-secret", format!("{prefix}_OAUTH_CLIENT_SECRET"))
                .help("OAuth2 client secret"),
        )
        .arg(
            text_arg("oauth-scope", format!("{prefix}_OAUTH_SCOPE"))
                .help("Optional space-delimited OAuth2 scope string"),
        );
    let cmd = add_jwks_jwt_args(cmd, prefix);
    let cmd = add_transport_args(cmd, prefix);
    let cmd = add_static_token_args(cmd);
    add_oauth_issuer_args(cmd, prefix)
}

/// Add `JWKS` / `JWT` validation args to a [`Command`].
fn add_jwks_jwt_args(cmd: Command, prefix: &str) -> Command {
    cmd.arg(
        text_arg("jwks-url", format!("{prefix}_JWKS_URL"))
            .help("OIDC JWKS endpoint URL for client token validation"),
    )
    .arg(
        text_arg("jwt-issuer", format!("{prefix}_JWT_ISSUER"))
            .help("Expected JWT issuer (iss claim)"),
    )
    .arg(
        text_arg("jwt-audience", format!("{prefix}_JWT_AUDIENCE"))
            .help("Expected JWT audience (aud claim)"),
    )
}

/// Add transport-related args to a [`Command`].
fn add_transport_args(cmd: Command, prefix: &str) -> Command {
    cmd.arg(
        text_arg("transport", format!("{prefix}_TRANSPORT"))
            .default_value("stdio")
            .help("Transport: stdio (default), http, or https"),
    )
    .arg(
        text_arg("bind", format!("{prefix}_BIND"))
            .help("Bind address for HTTP/HTTPS transport (e.g. 127.0.0.1:3000)"),
    )
    .arg(
        text_arg("tls-cert", format!("{prefix}_TLS_CERT"))
            .help("Path to the TLS certificate file (PEM) for HTTPS transport"),
    )
    .arg(
        text_arg("tls-key", format!("{prefix}_TLS_KEY"))
            .help("Path to the TLS private key file (PEM) for HTTPS transport"),
    )
}

/// Add static-token auth args (shared `MCP_TOKEN_` prefix) to a [`Command`].
fn add_static_token_args(cmd: Command) -> Command {
    cmd.arg(text_arg("mcp-token-header", "MCP_TOKEN_HEADER").long_help(
        "Static-token auth: header name the caller must supply (e.g. \
                 X-MCP-Token). When set, the initialize handshake is rejected \
                 unless the caller supplies this header with the matching token \
                 value.",
    ))
    .arg(text_arg("mcp-token-value", "MCP_TOKEN_VALUE").long_help(
        "Static-token auth: the expected token value. Required when \
                 --mcp-token-header is set.",
    ))
}

/// Add built-in `OAuth2` `JWT` issuer args to a [`Command`].
fn add_oauth_issuer_args(cmd: Command, prefix: &str) -> Command {
    cmd.arg(
        flag_arg("oauth-issuer", format!("{prefix}_OAUTH_ISSUER"))
            .help("Enable the built-in OAuth2 JWT issuer (HTTP/HTTPS only)"),
    )
    .arg(
        text_arg("oauth-issuer-client-id", format!("{prefix}_OAUTH_ISSUER_CLIENT_ID"))
            .long_help(
                "Client ID expected by the built-in OAuth2 issuer for \
                     client_credentials grant requests. Required when --oauth-issuer \
                     is set.",
            ),
    )
    .arg(
        text_arg("oauth-issuer-client-secret", format!("{prefix}_OAUTH_ISSUER_CLIENT_SECRET"))
            .long_help(
                "Client secret expected by the built-in OAuth2 issuer for \
                     client_credentials grant requests. Required when --oauth-issuer \
                     is set.",
            ),
    )
}

/// Create a standard text `--long` arg backed by an environment variable.
fn text_arg(long: &'static str, env_var: impl Into<String>) -> Arg {
    Arg::new(long).long(long).env(env_var.into())
}

/// Create a boolean flag `--long` backed by an environment variable.
fn flag_arg(long: &'static str, env_var: impl Into<String>) -> Arg {
    text_arg(long, env_var).action(ArgAction::SetTrue)
}

/// Parse CLI args for the service identified by `name` / `prefix`.
///
/// Exits the process with a clap-generated error message on invalid input.
pub(crate) fn parse(
    name: &'static str,
    about: &'static str,
    prefix: &str,
    auth: AuthType,
) -> ServiceArgs {
    let matches = build_command(name, about, prefix, auth).get_matches();
    parse_matches(&matches, auth)
}

/// Extract typed [`ServiceArgs`] from clap [`ArgMatches`].
fn parse_matches(m: &ArgMatches, auth: AuthType) -> ServiceArgs {
    let (credential1, credential2) = match auth {
        AuthType::ApiKey => (
            m.get_one::<String>("api-key").cloned().unwrap_or_default(),
            String::new(),
        ),
        AuthType::UsernamePassword => (
            m.get_one::<String>("username").cloned().unwrap_or_default(),
            m.get_one::<String>("password").cloned().unwrap_or_default(),
        ),
    };

    ServiceArgs {
        url: m.get_one::<String>("url").cloned().unwrap_or_default(),
        credential1,
        credential2,
        mode: m.get_one::<String>("mode").cloned().unwrap_or_default(),
        oauth_token_url: m.get_one::<String>("oauth-token-url").cloned(),
        oauth_client_id: m.get_one::<String>("oauth-client-id").cloned(),
        oauth_client_secret: m.get_one::<String>("oauth-client-secret").cloned(),
        oauth_scope: m.get_one::<String>("oauth-scope").cloned(),
        jwks_url: m.get_one::<String>("jwks-url").cloned(),
        jwt_issuer: m.get_one::<String>("jwt-issuer").cloned(),
        jwt_audience: m.get_one::<String>("jwt-audience").cloned(),
        transport: m
            .get_one::<String>("transport")
            .cloned()
            .unwrap_or_default(),
        bind: m.get_one::<String>("bind").cloned(),
        tls_cert: m.get_one::<String>("tls-cert").cloned(),
        tls_key: m.get_one::<String>("tls-key").cloned(),
        mcp_token_header: m.get_one::<String>("mcp-token-header").cloned(),
        mcp_token_value: m.get_one::<String>("mcp-token-value").cloned(),
        oauth_issuer: m.get_flag("oauth-issuer"),
        oauth_issuer_client_id: m.get_one::<String>("oauth-issuer-client-id").cloned(),
        oauth_issuer_client_secret: m.get_one::<String>("oauth-issuer-client-secret").cloned(),
    }
}
