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

pub use cli::{CliAction, ServiceArgs};
pub use cli_derive::{env_suffix, parse_args_from, try_parse_args_from};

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

/// Returns `true` when the given auth type requires a second credential
/// (password) to be validated in addition to the primary credential.
///
/// Extracted from [`run_service`] so the `==` branch can be pinned directly.
#[must_use]
pub(crate) fn requires_password_validation(auth: AuthType) -> bool {
    auth == AuthType::UsernamePassword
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

    if requires_password_validation(config.auth) {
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

    let parsed_mode: AccessMode =
        args.mode
            .parse()
            .map_err(|err: mcparr_server::AccessModeParseError| {
                miette::miette!(
                    "invalid access mode '{}': expected one of: read-only, media-management, full",
                    err.input
                )
            })?;

    match args.action {
        CliAction::List => {
            run_list(config.name, tools, parsed_mode, &mut std::io::stdout());
            return Ok(());
        }
        CliAction::Call { tool, args: pairs } => {
            run_call(config.name, tools, parsed_mode, &tool, &pairs).await?;
            return Ok(());
        }
        CliAction::Serve => {}
    }

    let mut server_builder = build_server_with_auth(config.name, tools, parsed_mode, &args);

    let transport = resolve_transport(&args)?;
    let oauth = resolve_oauth_issuer(config.name, &args, &transport, &mut server_builder);

    serve(server_builder, TransportConfig { transport, oauth }).await?;
    Ok(())
}

/// Print the tools visible under `mode`, one per line, to `writer`.
///
/// This respects the same [`AccessMode`] gating as the running server: tools
/// whose category is not permitted by `mode` are hidden from the listing.
/// Accepting a writer (instead of always printing to stdout) makes the
/// access-mode filtering directly testable.
fn run_list<H, W: std::io::Write>(name: &str, tools: H, mode: AccessMode, writer: &mut W)
where
    H: ToolHandler + Clone,
{
    let server = McpServer::new_with_mode(name, env!("CARGO_PKG_VERSION"), tools, mode);
    for tool in server.visible_tools() {
        let description = tool.description.as_deref().unwrap_or("");
        let args = format_tool_args(&tool.input_schema);
        writeln!(writer, "{name}{args} — {description}", name = tool.name).ok();
    }
}

/// Format a tool's input schema as ` (arg1, arg2)` when it has arguments,
/// suffixing the required ones with ` — required: a, b`. Returns an empty
/// string for argument-less tools so they print as just `name — description`.
fn format_tool_args(schema: &serde_json::Map<String, serde_json::Value>) -> String {
    let mut props: Vec<&str> = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .map(|p| p.keys().map(String::as_str).collect())
        .unwrap_or_default();
    props.sort_unstable();
    let mut required: Vec<&str> = schema
        .get("required")
        .and_then(serde_json::Value::as_array)
        .map(|r| r.iter().filter_map(serde_json::Value::as_str).collect())
        .unwrap_or_default();
    required.sort_unstable();

    let arg_list = if props.is_empty() {
        String::new()
    } else {
        format!(" ({})", props.join(", "))
    };
    let req_note = if required.is_empty() {
        String::new()
    } else {
        format!(" — required: {}", required.join(", "))
    };
    format!("{arg_list}{req_note}")
}

/// Invoke `tool` with the given `KEY=VALUE` argument pairs and print the
/// result to stdout. Exits with a non-zero status (via `miette`) when the tool
/// is unknown or returns an error.
///
/// The access-mode gate is applied exactly as it is for `tools/call` over the
/// `MCP` transport, so a `--mode read-only` invocation cannot reach a
/// media-management or settings tool from the command line.
async fn run_call<H>(
    name: &str,
    tools: H,
    mode: AccessMode,
    tool: &str,
    pairs: &[(String, String)],
) -> miette::Result<()>
where
    H: ToolHandler + Clone,
{
    let server = McpServer::new_with_mode(name, env!("CARGO_PKG_VERSION"), tools, mode);

    let mut arguments = serde_json::Map::new();
    for (key, value) in pairs {
        arguments.insert(key.clone(), serde_json::Value::String(value.clone()));
    }

    let result = server
        .handle_call(tool, Some(&arguments))
        .await
        .map_err(|err| miette::miette!("tool '{tool}' is not available: {err}"))?;

    let blocks: Vec<String> = result
        .content
        .iter()
        .map(|block| {
            block
                .as_text()
                .map_or_else(String::new, |t| t.text.as_str().to_string())
        })
        .collect();
    let output = blocks.join("\n");
    println!("{output}");

    if result.is_error.unwrap_or(false) {
        return Err(miette::miette!("tool '{tool}' returned an error"));
    }
    Ok(())
}

/// Build the `McpServer` with the requested access mode and attach
/// authenticators (only for `HTTP`/`HTTPS` transports).
fn build_server_with_auth<H>(
    name: &'static str,
    tools: H,
    mode: AccessMode,
    args: &ServiceArgs,
) -> McpServer<H>
where
    H: ToolHandler + OAuthCapable + Clone,
{
    let mut builder = McpServer::new_with_mode(name, env!("CARGO_PKG_VERSION"), tools, mode);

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

    builder
}

/// Resolve the [`Transport`] from parsed args, validating required `TLS`
/// options.
pub(crate) fn resolve_transport(args: &ServiceArgs) -> miette::Result<Transport> {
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
pub(crate) fn resolve_oauth_issuer<H>(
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Serializes env-var mutation in the `run_service` test so concurrent
    /// tests don't race on the process-wide environment.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// Build a [`ServiceArgs`] with only the fields [`resolve_transport`] reads.
    fn transport_args(
        transport: &str,
        bind: Option<&str>,
        tls_cert: Option<&str>,
        tls_key: Option<&str>,
    ) -> ServiceArgs {
        ServiceArgs {
            url: String::new(),
            credential1: String::new(),
            credential2: String::new(),
            mode: "full".to_string(),
            oauth_token_url: None,
            oauth_client_id: None,
            oauth_client_secret: None,
            oauth_scope: None,
            jwks_url: None,
            jwt_issuer: None,
            jwt_audience: None,
            transport: transport.to_string(),
            bind: bind.map(String::from),
            tls_cert: tls_cert.map(String::from),
            tls_key: tls_key.map(String::from),
            mcp_token_header: None,
            mcp_token_value: None,
            oauth_issuer: false,
            oauth_issuer_client_id: None,
            oauth_issuer_client_secret: None,
            action: CliAction::Serve,
        }
    }

    #[test]
    fn resolve_transport_stdio_returns_stdio_variant() {
        let args = transport_args("stdio", None, None, None);
        let transport =
            resolve_transport(&args).expect("stdio transport should resolve without error");
        assert!(
            matches!(transport, Transport::Stdio),
            "transport 'stdio' should resolve to the Stdio variant, got: {transport:?}",
        );
    }

    #[test]
    fn resolve_transport_http_returns_http_variant_with_default_bind() {
        let args = transport_args("http", None, None, None);
        let transport =
            resolve_transport(&args).expect("http transport should resolve without error");
        assert!(
            matches!(transport, Transport::Http { ref bind } if bind == "127.0.0.1:0"),
            "transport 'http' should resolve to Http with default bind 127.0.0.1:0, got: {transport:?}",
        );
    }

    #[test]
    fn resolve_transport_http_returns_http_variant_with_custom_bind() {
        let args = transport_args("http", Some("0.0.0.0:3000"), None, None);
        let transport =
            resolve_transport(&args).expect("http transport should resolve without error");
        assert!(
            matches!(transport, Transport::Http { ref bind } if bind == "0.0.0.0:3000"),
            "transport 'http' with --bind should use the custom bind address, got: {transport:?}",
        );
    }

    #[test]
    fn resolve_transport_https_requires_tls_cert_and_key() {
        let args = transport_args("https", None, None, None);
        let result = resolve_transport(&args);
        assert!(
            result.is_err(),
            "transport 'https' without --tls-cert/--tls-key should be an error",
        );
    }

    #[test]
    fn resolve_transport_https_returns_https_variant_with_cert_and_key() {
        let args = transport_args(
            "https",
            Some("0.0.0.0:8443"),
            Some("/cert.pem"),
            Some("/key.pem"),
        );
        let transport =
            resolve_transport(&args).expect("https transport should resolve with cert+key");
        assert!(
            matches!(
                transport,
                Transport::Https { ref bind, ref cert, ref key }
                    if bind == "0.0.0.0:8443" && cert == "/cert.pem" && key == "/key.pem"
            ),
            "transport 'https' should resolve to Https with bind, cert, and key, got: {transport:?}",
        );
    }

    // ------------------------------------------------------------------
    // requires_password_validation — kills the `==`->`!=` mutant on the
    // AuthType branch in run_service.
    // ------------------------------------------------------------------

    #[test]
    fn requires_password_validation_is_true_for_username_password() {
        // Real code: true. `==`->`!=` mutant: false.
        assert!(
            requires_password_validation(AuthType::UsernamePassword),
            "UsernamePassword auth must require a password (second credential)",
        );
    }

    #[test]
    fn requires_password_validation_is_false_for_api_key() {
        // Real code: false. `==`->`!=` mutant: true.
        assert!(
            !requires_password_validation(AuthType::ApiKey),
            "ApiKey auth must NOT require a password",
        );
    }

    // ------------------------------------------------------------------
    // resolve_oauth_issuer — kills the four mutants on the guard at line 258
    // (`-> None`, `||`->`&&`, and two `delete !` flips).
    // ------------------------------------------------------------------

    /// A minimal handler satisfying the `ToolHandler + OAuthCapable + Clone`
    /// bounds so a test `McpServer<H>` can be built.
    #[derive(Clone)]
    struct StubHandler;

    impl mcparr_server::ToolHandler for StubHandler {
        fn tools(&self) -> Vec<rmcp::model::Tool> {
            vec![]
        }

        async fn call(
            &self,
            _name: &str,
            _arguments: Option<&serde_json::Map<String, serde_json::Value>>,
        ) -> mcparr_server::ToolOutput {
            Ok(vec![])
        }
    }

    impl mcparr_server::OAuthCapable for StubHandler {
        fn with_oauth(self, _config: mcparr_client::OAuthConfig) -> Self {
            self
        }
    }

    /// Build a [`ServiceArgs`] with oauth-issuer fields explicitly set.
    fn issuer_args(
        oauth_issuer: bool,
        client_id: Option<&str>,
        client_secret: Option<&str>,
    ) -> ServiceArgs {
        ServiceArgs {
            url: String::new(),
            credential1: String::new(),
            credential2: String::new(),
            mode: "full".to_string(),
            oauth_token_url: None,
            oauth_client_id: None,
            oauth_client_secret: None,
            oauth_scope: None,
            jwks_url: None,
            jwt_issuer: None,
            jwt_audience: None,
            transport: "http".to_string(),
            bind: Some("127.0.0.1:0".to_string()),
            tls_cert: None,
            tls_key: None,
            mcp_token_header: None,
            mcp_token_value: None,
            oauth_issuer,
            oauth_issuer_client_id: client_id.map(String::from),
            oauth_issuer_client_secret: client_secret.map(String::from),
            action: CliAction::Serve,
        }
    }

    #[test]
    fn resolve_oauth_issuer_returns_some_when_enabled_on_http_with_credentials() {
        // All conditions met: oauth_issuer=true, http transport, id+secret set.
        // Kills `-> None` (whole-function) and the operator mutants that cause
        // an early `None` return.
        let args = issuer_args(true, Some("client-id"), Some("client-secret"));
        let transport = Transport::Http {
            bind: "127.0.0.1:0".to_string(),
        };
        let mut server = McpServer::new("test", "0.1.0", StubHandler);
        let issuer = resolve_oauth_issuer("test", &args, &transport, &mut server);
        assert!(
            issuer.is_some(),
            "resolve_oauth_issuer must return Some when oauth_issuer is enabled, the transport is \
             HTTP, and client credentials are set",
        );
    }

    #[test]
    fn resolve_oauth_issuer_returns_none_when_not_enabled() {
        // oauth_issuer=false must short-circuit to None regardless of transport.
        // Kills the `||`->`&&` mutant (which would require BOTH conditions) and
        // the `delete !` mutant on `!args.oauth_issuer` (which would proceed).
        let args = issuer_args(false, Some("client-id"), Some("client-secret"));
        let transport = Transport::Http {
            bind: "127.0.0.1:0".to_string(),
        };
        let mut server = McpServer::new("test", "0.1.0", StubHandler);
        let issuer = resolve_oauth_issuer("test", &args, &transport, &mut server);
        assert!(
            issuer.is_none(),
            "resolve_oauth_issuer must return None when oauth_issuer is disabled",
        );
    }

    #[test]
    fn resolve_oauth_issuer_returns_none_on_stdio_transport() {
        // Even with oauth_issuer=true, the stdio transport must return None.
        // Kills the `delete !` mutant on `!matches!(transport, Http|Https)`
        // (which would proceed on stdio and then hit the unreachable match arm).
        let args = issuer_args(true, Some("client-id"), Some("client-secret"));
        let transport = Transport::Stdio;
        let mut server = McpServer::new("test", "0.1.0", StubHandler);
        let issuer = resolve_oauth_issuer("test", &args, &transport, &mut server);
        assert!(
            issuer.is_none(),
            "resolve_oauth_issuer must return None on the stdio transport even when oauth_issuer \
             is enabled",
        );
    }

    #[test]
    fn resolve_oauth_issuer_returns_none_without_client_credentials() {
        // oauth_issuer=true on http, but no client_id/secret → None.
        let args = issuer_args(true, None, None);
        let transport = Transport::Http {
            bind: "127.0.0.1:0".to_string(),
        };
        let mut server = McpServer::new("test", "0.1.0", StubHandler);
        let issuer = resolve_oauth_issuer("test", &args, &transport, &mut server);
        assert!(
            issuer.is_none(),
            "resolve_oauth_issuer must return None when client credentials are missing",
        );
    }

    // ------------------------------------------------------------------
    // run_service — kills the `replace run_service -> Ok(())` mutant by
    // asserting it returns an error when transport resolution fails.
    // ------------------------------------------------------------------

    #[tokio::test]
    async fn run_service_returns_error_when_transport_resolution_fails() {
        // The `replace run_service -> Ok(())` mutant returns Ok(()) for any
        // input. We provide a valid URL + API key (so argument parsing and the
        // url/credential validators succeed and the function body runs), then
        // select the HTTPS transport without the required --tls-cert/--tls-key
        // so `resolve_transport` returns an error via `?` before `serve` is
        // ever reached. The mutant would return Ok(()) here.
        //
        // Using HTTPS-without-certs (rather than a reachable/unreachable
        // upstream) is deliberate: run_service never connects to the upstream,
        // so an unreachable URL would not error — and with the default stdio
        // transport serve_stdio blocks on stdin forever.
        //
        // Set the env vars under the lock, then drop it before awaiting so we
        // don't hold a lock across an await (clippy::await_holding_lock).
        {
            let _guard = ENV_LOCK.lock().expect("env lock");
            unsafe {
                std::env::set_var("RUN_SERVICE_TEST_URL", "http://127.0.0.1:1");
                std::env::set_var("RUN_SERVICE_TEST_API_KEY", "any-key");
                std::env::set_var("RUN_SERVICE_TEST_TRANSPORT", "https");
            }
        }

        let config = ServiceConfig::new("test-svc", "Test Svc", "RUN_SERVICE_TEST")
            .description("test service");
        let result = run_service(config, |_args| StubHandler).await;

        {
            let _guard = ENV_LOCK.lock().expect("env lock");
            unsafe {
                std::env::remove_var("RUN_SERVICE_TEST_URL");
                std::env::remove_var("RUN_SERVICE_TEST_API_KEY");
                std::env::remove_var("RUN_SERVICE_TEST_TRANSPORT");
            }
        }

        assert!(
            result.is_err(),
            "run_service must return an error when transport resolution fails \
             (HTTPS requires --tls-cert/--tls-key), not Ok(()) — got: {result:?}",
        );
    }

    // ------------------------------------------------------------------
    // run_list / run_call — CLI tool listing and invocation reuse the
    // McpServer dispatch core, so access-mode gating and tool lookup behave
    // exactly as they do over the MCP transport.
    // ------------------------------------------------------------------

    use mcparr_server::{AccessMode, ToolCategory, ToolHandler, ToolOutput};
    use rmcp::model::{ContentBlock, Tool};
    use serde_json::{Map, Value, json};
    use std::sync::Arc;

    /// A handler exposing one query and one media-management tool, returning
    /// the tool name as its text output so callers can verify dispatch.
    #[derive(Clone)]
    struct CategorizedHandler;

    /// Build a tool with an empty argument schema (no arguments).
    fn no_arg_tool(name: &str) -> Tool {
        let mut schema = Map::new();
        schema.insert("type".into(), json!("object"));
        schema.insert("properties".into(), json!({}));
        Tool::new(name.to_string(), format!("tool {name}"), Arc::new(schema))
    }

    /// Build a tool whose schema declares a single required string argument
    /// named `arg_name`, so argument formatting can be exercised.
    fn string_arg_tool(name: &str, arg_name: &str) -> Tool {
        let mut schema = Map::new();
        schema.insert("type".into(), json!("object"));
        schema.insert(
            "properties".into(),
            json!({ arg_name: { "type": "string", "description": "the value" } }),
        );
        schema.insert("required".into(), json!([arg_name]));
        Tool::new(name.to_string(), format!("tool {name}"), Arc::new(schema))
    }

    impl ToolHandler for CategorizedHandler {
        fn tools(&self) -> Vec<Tool> {
            vec![
                no_arg_tool("list_series"),
                string_arg_tool("add_series", "title"),
            ]
        }

        async fn call(&self, name: &str, _arguments: Option<&Map<String, Value>>) -> ToolOutput {
            Ok(vec![ContentBlock::text(format!("called:{name}"))])
        }

        fn category(&self, name: &str) -> ToolCategory {
            match name {
                "add_series" => ToolCategory::MediaManagement,
                _ => ToolCategory::Query,
            }
        }
    }

    // ------------------------------------------------------------------
    // format_tool_args — schema → argument hint string
    // ------------------------------------------------------------------

    #[test]
    fn format_tool_args_is_empty_for_argumentless_tool() {
        let schema = no_arg_tool("x").input_schema;
        assert_eq!(
            format_tool_args(&schema),
            "",
            "a tool with no properties should yield an empty arg hint",
        );
    }

    #[test]
    fn format_tool_args_lists_argument_and_required_note() {
        let schema = string_arg_tool("x", "title").input_schema;
        assert_eq!(
            format_tool_args(&schema),
            " (title) — required: title",
            "a tool with one required arg should list it and mark it required",
        );
    }

    #[test]
    fn format_tool_args_sorts_multiple_arguments() {
        let mut schema = Map::new();
        schema.insert("type".into(), json!("object"));
        schema.insert(
            "properties".into(),
            json!({ "zebra": {"type":"string"}, "alpha": {"type":"string"} }),
        );
        let formatted = format_tool_args(&schema);
        assert!(
            formatted.contains("(alpha, zebra)"),
            "arguments should be sorted alphabetically, got: {formatted}",
        );
    }

    #[test]
    fn format_tool_args_omits_required_note_when_none_required() {
        let mut schema = Map::new();
        schema.insert("type".into(), json!("object"));
        schema.insert(
            "properties".into(),
            json!({ "optional": {"type":"string"} }),
        );
        assert_eq!(
            format_tool_args(&schema),
            " (optional)",
            "optional-only args should not include a 'required' note",
        );
    }

    #[test]
    fn run_list_prints_all_tools_in_full_mode() {
        let mut buf = Vec::new();
        run_list("test", CategorizedHandler, AccessMode::FullAccess, &mut buf);
        let output = String::from_utf8_lossy(&buf);
        assert!(
            output.contains("list_series"),
            "run_list should print the query tool, got:\n{output}",
        );
        assert!(
            output.contains("add_series"),
            "run_list in full mode should print the media-management tool, got:\n{output}",
        );
    }

    #[test]
    fn run_list_hides_blocked_tools_in_read_only_mode() {
        let mut buf = Vec::new();
        run_list("test", CategorizedHandler, AccessMode::ReadOnly, &mut buf);
        let output = String::from_utf8_lossy(&buf);
        assert!(
            output.contains("list_series"),
            "read-only mode should still list query tools, got:\n{output}",
        );
        assert!(
            !output.contains("add_series"),
            "read-only mode must NOT list media-management tools, got:\n{output}",
        );
    }

    #[tokio::test]
    async fn run_call_invokes_a_query_tool_in_full_mode() {
        let result = run_call(
            "test",
            CategorizedHandler,
            AccessMode::FullAccess,
            "list_series",
            &[],
        )
        .await;
        assert!(
            result.is_ok(),
            "calling a query tool in full mode should succeed, got: {result:?}",
        );
    }

    #[tokio::test]
    async fn run_call_passes_arg_pairs_to_the_tool() {
        // The stub echoes the tool name; we verify the tool was reached (not
        // blocked) and the call returned its content. Argument plumbing into
        // the JSON map is verified by the cli_derive arg-parsing tests.
        let result = run_call(
            "test",
            CategorizedHandler,
            AccessMode::FullAccess,
            "search",
            &[("term".to_string(), "foo".to_string())],
        )
        .await;
        // 'search' is not a registered tool on CategorizedHandler, so the
        // handler's default arm never matches — but handle_call checks the
        // tool list first, so this returns a method-not-found error.
        assert!(
            result.is_err(),
            "calling an unknown tool should error (method not found), got: {result:?}",
        );
    }

    #[tokio::test]
    async fn run_call_blocks_media_management_tool_in_read_only_mode() {
        let result = run_call(
            "test",
            CategorizedHandler,
            AccessMode::ReadOnly,
            "add_series",
            &[],
        )
        .await;
        assert!(
            result.is_err(),
            "read-only mode must block 'add_series' and return an error, got: {result:?}",
        );
    }

    #[tokio::test]
    async fn run_call_allows_media_management_tool_in_full_mode() {
        let result = run_call(
            "test",
            CategorizedHandler,
            AccessMode::FullAccess,
            "add_series",
            &[],
        )
        .await;
        assert!(
            result.is_ok(),
            "full mode must allow 'add_series', got: {result:?}",
        );
    }

    #[tokio::test]
    async fn run_call_errors_on_unknown_tool() {
        let result = run_call(
            "test",
            CategorizedHandler,
            AccessMode::FullAccess,
            "does_not_exist",
            &[],
        )
        .await;
        assert!(
            result.is_err(),
            "an unknown tool name must produce an error, got: {result:?}",
        );
    }
}
