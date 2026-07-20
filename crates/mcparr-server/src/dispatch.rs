//! `McpServer` — bridges `MCP` `JSON-RPC` requests to [`ToolHandler`]
//! invocations.
//!
//! [`McpServer`] wraps any [`ToolHandler`] and implements
//! the `rmcp` `ServerHandler` trait. The dispatch logic lives in
//! [`McpServer::handle_call`], which is a plain `async` method (no
//! `RequestContext` dependency) so it can be unit-tested directly.

use std::future::Future;
use std::sync::Arc;

use mcparr_auth::{AuthProvider, Authenticator, Credentials};
use rmcp::RoleServer;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestMethod, CallToolResult, ContentBlock, ErrorData, Implementation,
    InitializeRequestParams, InitializeResult, ListToolsResult, PaginatedRequestParams,
    ProtocolVersion, ServerCapabilities, ServerInfo, Tool, ToolsCapability,
};
use rmcp::service::RequestContext;

use crate::{AccessMode, ToolHandler, ToolOutput};

/// An `MCP` server that dispatches `tools/list` and `tools/call` requests to a
/// wrapped [`ToolHandler`].
///
/// Construct with [`McpServer::new`], [`McpServer::new_read_only`], or
/// [`McpServer::new_media_management`], then serve over any `rmcp` transport
/// (e.g. `stdio`).
///
/// The server's [`AccessMode`] determines which tool categories are
/// permitted. Tools that are blocked by the access mode are rejected with a
/// tool-level error before the handler is invoked.
pub struct McpServer<H> {
    /// Human-readable server name, advertised in the `initialize` response.
    name: String,
    /// Server version, advertised in the `initialize` response.
    version: String,
    /// The wrapped tool handler.
    handler: H,
    /// The access mode, determining which tool categories are permitted.
    mode: AccessMode,
    /// Composable authenticators. When non-empty, the `initialize` handshake
    /// is rejected unless the client satisfies *any* one of them (additive
    /// auth). Adding a new auth mode means appending an [`Authenticator`]
    /// here — the core server needs no changes.
    authenticators: Vec<Arc<dyn Authenticator>>,
}

impl<H: ToolHandler> Clone for McpServer<H>
where
    H: Clone,
{
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            version: self.version.clone(),
            handler: self.handler.clone(),
            mode: self.mode,
            authenticators: self.authenticators.clone(),
        }
    }
}

impl<H: ToolHandler> McpServer<H> {
    /// Construct a new `MCP` server in full-access mode.
    ///
    /// `name` and `version` are advertised to the client in the `initialize`
    /// response's `serverInfo` field.
    #[must_use]
    pub fn new(name: impl Into<String>, version: impl Into<String>, handler: H) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            handler,
            mode: AccessMode::FullAccess,
            authenticators: vec![],
        }
    }

    /// Construct a new `MCP` server in read-only mode.
    ///
    /// Only query tools (list, status, queue) are permitted; all other tools
    /// are rejected with a tool-level error before the handler is invoked.
    #[must_use]
    pub fn new_read_only(name: impl Into<String>, version: impl Into<String>, handler: H) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            handler,
            mode: AccessMode::ReadOnly,
            authenticators: vec![],
        }
    }

    /// Construct a new `MCP` server in media-management mode.
    ///
    /// Query and media-management tools are permitted; settings changes are
    /// blocked. This allows an `LLM` to add series, check download queues, and
    /// manage media — but not change application configuration.
    #[must_use]
    pub fn new_media_management(
        name: impl Into<String>,
        version: impl Into<String>,
        handler: H,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            handler,
            mode: AccessMode::MediaManagement,
            authenticators: vec![],
        }
    }

    /// Construct a new `MCP` server with an explicit [`AccessMode`].
    ///
    /// This is the generic constructor used by the binary framework to apply
    /// the access mode parsed from the environment or `CLI` configuration.
    /// The named constructors ([`McpServer::new`],
    /// [`McpServer::new_read_only`], [`McpServer::new_media_management`])
    /// are convenience wrappers around this method.
    #[must_use]
    pub fn new_with_mode(
        name: impl Into<String>,
        version: impl Into<String>,
        handler: H,
        mode: AccessMode,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            handler,
            mode,
            authenticators: vec![],
        }
    }

    /// Attach an `OIDC`/`JWKS` [`AuthProvider`] so that the `initialize`
    /// handshake is rejected unless the client presents a valid `JWT` bearer
    /// token in the request `_meta.authorization` field.
    ///
    /// This is a convenience wrapper around [`McpServer::with_authenticator`]
    /// for the common case of a single JWKS-backed bearer-token authenticator.
    #[must_use]
    pub fn with_auth(self, provider: AuthProvider) -> Self {
        self.with_authenticator(provider)
    }

    /// Attach an [`Authenticator`] to the server's auth chain.
    ///
    /// Multiple authenticators may be added; the `initialize` handshake succeeds
    /// if *any* one of them accepts the supplied credentials. This is the
    /// composable auth mechanism: adding a new auth mode (static token, bearer,
    /// etc.) is a matter of calling this method with a new [`Authenticator`]
    /// impl — the core server and existing binaries need no changes.
    #[must_use]
    pub fn with_authenticator<A: Authenticator>(mut self, authenticator: A) -> Self {
        self.authenticators.push(Arc::new(authenticator));
        self
    }

    /// Return the server's current [`AccessMode`].
    #[must_use]
    pub fn access_mode(&self) -> AccessMode {
        self.mode
    }

    /// Return the number of configured authenticators.
    ///
    /// When this is `0`, the `initialize` handshake skips credential
    /// validation entirely. This is the expected state for the `stdio`
    /// transport, where the OS already controls access via process
    /// ownership and requiring credentials would serve no security purpose.
    #[must_use]
    pub fn authenticator_count(&self) -> usize {
        self.authenticators.len()
    }

    /// Returns `true` when the `initialize` handshake must validate client
    /// credentials, i.e. at least one authenticator is configured.
    ///
    /// This is the testable form of the guard inside [`ServerHandler::initialize`]:
    /// the trait method cannot be exercised without a live `rmcp` transport, so
    /// the decision is exposed here for direct unit testing.
    #[must_use]
    pub fn requires_auth(&self) -> bool {
        !self.authenticators.is_empty()
    }

    /// Return the list of tools visible under the server's current
    /// [`AccessMode`].
    ///
    /// Tools whose [`ToolCategory`] is not permitted by the access mode are
    /// excluded. This is the testable core of the `tools/list` handler: the
    /// trait method [`ServerHandler::list_tools`] delegates here.
    ///
    /// Filtering at the listing layer (not just the dispatch layer) prevents
    /// leaking the names and descriptions of blocked tools to clients who are
    /// not permitted to invoke them — a defence-in-depth measure that
    /// complements the dispatch-level check in [`McpServer::handle_call`].
    #[must_use]
    pub fn visible_tools(&self) -> Vec<Tool> {
        self.handler
            .tools()
            .into_iter()
            .filter(|t| self.mode.permits(self.handler.category(t.name.as_ref())))
            .collect()
    }

    /// Dispatch a `tools/call` request by name.
    ///
    /// This is the testable core of the server: it does not require a
    /// [`RequestContext`] and can be called directly from tests. The trait
    /// method [`ServerHandler::call_tool`] delegates here.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorData`] (`method_not_found`) when the tool name is not
    /// among the handler's advertised tools.
    pub async fn handle_call(
        &self,
        name: &str,
        arguments: Option<&serde_json::Map<String, serde_json::Value>>,
    ) -> Result<CallToolResult, ErrorData> {
        let tools = self.handler.tools();
        let _tool = tools
            .iter()
            .find(|t| t.name.as_ref() == name)
            .ok_or_else(ErrorData::method_not_found::<CallToolRequestMethod>)?;

        let category = self.handler.category(name);
        if !self.mode.permits(category) {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "server is in {mode:?} mode and tool '{name}' is categorized as {category:?}",
                mode = self.mode,
            ))]));
        }

        match self.handler.call(name, arguments).await {
            ToolOutput::Ok(content) => Ok(CallToolResult::success(content)),
            ToolOutput::Err(content) => Ok(CallToolResult::error(content)),
        }
    }
}

impl<H: ToolHandler> ServerHandler for McpServer<H> {
    fn get_info(&self) -> ServerInfo {
        let mut info = ServerInfo::default();
        info.protocol_version = ProtocolVersion::V_2025_11_25;
        let mut caps = ServerCapabilities::default();
        caps.tools = Some(ToolsCapability::default());
        info.capabilities = caps;
        info.server_info = Implementation::new(self.name.clone(), self.version.clone());
        info
    }

    fn initialize(
        &self,
        _request: InitializeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<InitializeResult, ErrorData>> {
        let info = self.get_info();
        let authenticators = self.authenticators.clone();

        async move {
            if self.requires_auth() {
                let mut creds = Credentials::empty();
                // rmcp strips `_meta` from `InitializeRequestParams` during
                // deserialization and moves it into the request context's
                // `meta` field (see rmcp's custom `Deserialize` for `Request`).
                // We must therefore read credentials from `context.meta`, not
                // from `request.meta` (which is always `None` on the wire).
                for (key, value) in &context.meta.0 {
                    if let Some(s) = value.as_str() {
                        creds = creds.with_meta(key.clone(), s.to_string());
                    }
                }

                let mut last_error = None;
                for auth in &authenticators {
                    match auth.authenticate(&creds).await {
                        Ok(()) => {
                            last_error = None;
                            break;
                        }
                        Err(err) => last_error = Some(err),
                    }
                }

                if let Some(err) = last_error {
                    return Err(ErrorData::invalid_params(
                        format!("authentication failed: {err}"),
                        None,
                    ));
                }
            }
            Ok(info)
        }
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> {
        let tools = self.visible_tools();
        std::future::ready(Ok(ListToolsResult::with_all_items(tools)))
    }

    fn call_tool(
        &self,
        request: rmcp::model::CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<CallToolResult, ErrorData>> + Send {
        let name: String = request.name.to_string();
        let args = request.arguments;
        async move { self.handle_call(&name, args.as_ref()).await }
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::{AccessMode, ToolCategory, ToolHandler, ToolOutput};
    use rmcp::model::{ContentBlock, Tool};
    use serde_json::{Map, Value, json};
    use std::sync::Arc;

    /// A mock `ToolHandler` that returns predefined tools and call results,
    /// with configurable tool categories.
    struct MockHandler {
        tool_defs: Vec<Tool>,
        categories: Vec<(&'static str, ToolCategory)>,
        success_result: Option<Vec<String>>,
        error_result: Option<Vec<String>>,
    }

    impl MockHandler {
        fn success(tool_defs: Vec<Tool>, texts: Vec<String>) -> Self {
            Self {
                tool_defs,
                categories: vec![],
                success_result: Some(texts),
                error_result: None,
            }
        }

        fn with_categories(
            tool_defs: Vec<Tool>,
            categories: Vec<(&'static str, ToolCategory)>,
            texts: Vec<String>,
        ) -> Self {
            Self {
                tool_defs,
                categories,
                success_result: Some(texts),
                error_result: None,
            }
        }

        fn error(tool_defs: Vec<Tool>, texts: Vec<String>) -> Self {
            Self {
                tool_defs,
                categories: vec![],
                success_result: None,
                error_result: Some(texts),
            }
        }
    }

    impl ToolHandler for MockHandler {
        fn tools(&self) -> Vec<Tool> {
            self.tool_defs.clone()
        }

        async fn call(&self, _name: &str, _arguments: Option<&Map<String, Value>>) -> ToolOutput {
            if let Some(texts) = &self.success_result {
                ToolOutput::Ok(
                    texts
                        .iter()
                        .map(|t| ContentBlock::text(t.clone()))
                        .collect(),
                )
            } else if let Some(texts) = &self.error_result {
                ToolOutput::Err(
                    texts
                        .iter()
                        .map(|t| ContentBlock::text(t.clone()))
                        .collect(),
                )
            } else {
                ToolOutput::Ok(vec![])
            }
        }

        fn category(&self, name: &str) -> ToolCategory {
            self.categories
                .iter()
                .find(|(n, _)| *n == name)
                .map_or(ToolCategory::Query, |(_, c)| *c)
        }
    }

    /// Build a minimal tool for testing.
    fn test_tool(name: &str) -> Tool {
        let mut schema = Map::new();
        schema.insert("type".into(), json!("object"));
        Tool::new(name.to_string(), "test tool".to_string(), Arc::new(schema))
    }

    mod handle_call {
        use super::*;

        #[tokio::test]
        async fn returns_success_when_handler_returns_ok() {
            let handler = MockHandler::success(vec![test_tool("greet")], vec!["hello".into()]);
            let server = McpServer::new("test", "0.1.0", handler);

            let result = server
                .handle_call("greet", None)
                .await
                .expect("a known tool should produce a result");

            assert!(
                !result.is_error.unwrap_or(false),
                "a successful call should not be marked as an error",
            );
            assert_eq!(
                result.content.len(),
                1,
                "the result should contain exactly one content block",
            );
        }

        #[tokio::test]
        async fn returns_tool_error_when_handler_returns_err() {
            let handler =
                MockHandler::error(vec![test_tool("fail")], vec!["something went wrong".into()]);
            let server = McpServer::new("test", "0.1.0", handler);

            let result = server
                .handle_call("fail", None)
                .await
                .expect("a known tool should produce a result, even on error");

            assert!(
                result.is_error.unwrap_or(false),
                "an error result should have is_error set to true",
            );
        }

        #[tokio::test]
        async fn returns_method_not_found_for_unknown_tool() {
            let handler = MockHandler::success(vec![], vec![]);
            let server = McpServer::new("test", "0.1.0", handler);

            let error = server
                .handle_call("nonexistent", None)
                .await
                .expect_err("an unknown tool name should produce an ErrorData");

            assert_eq!(
                error.code,
                rmcp::model::ErrorCode::METHOD_NOT_FOUND,
                "unknown tools should return METHOD_NOT_FOUND, got code {:?}",
                error.code,
            );
        }
    }

    mod access_modes {
        use super::*;

        fn categorized_handler() -> MockHandler {
            MockHandler::with_categories(
                vec![
                    test_tool("list_series"),
                    test_tool("add_series"),
                    test_tool("update_settings"),
                ],
                vec![
                    ("list_series", ToolCategory::Query),
                    ("add_series", ToolCategory::MediaManagement),
                    ("update_settings", ToolCategory::Settings),
                ],
                vec!["done".into()],
            )
        }

        #[tokio::test]
        async fn full_access_allows_all_categories() {
            let server = McpServer::new("test", "0.1.0", categorized_handler());
            assert_eq!(
                server.access_mode(),
                AccessMode::FullAccess,
                "new() should create a full-access server",
            );

            for tool in ["list_series", "add_series", "update_settings"] {
                let result = server
                    .handle_call(tool, None)
                    .await
                    .expect("a known tool should produce a result");
                assert!(
                    !result.is_error.unwrap_or(false),
                    "full-access mode should allow '{tool}'",
                );
            }
        }

        #[tokio::test]
        async fn read_only_allows_only_query_tools() {
            let server = McpServer::new_read_only("test", "0.1.0", categorized_handler());
            assert_eq!(
                server.access_mode(),
                AccessMode::ReadOnly,
                "new_read_only() should create a read-only server",
            );

            let query_result = server
                .handle_call("list_series", None)
                .await
                .expect("a known tool should produce a result");
            assert!(
                !query_result.is_error.unwrap_or(false),
                "read-only mode should allow query tools",
            );

            for tool in ["add_series", "update_settings"] {
                let result = server
                    .handle_call(tool, None)
                    .await
                    .expect("a known tool should produce a result");
                assert!(
                    result.is_error.unwrap_or(false),
                    "read-only mode should block '{tool}'",
                );
            }
        }

        #[tokio::test]
        async fn media_management_allows_query_and_media_but_not_settings() {
            let server = McpServer::new_media_management("test", "0.1.0", categorized_handler());
            assert_eq!(
                server.access_mode(),
                AccessMode::MediaManagement,
                "new_media_management() should create a media-management server",
            );

            let query_result = server
                .handle_call("list_series", None)
                .await
                .expect("a known tool should produce a result");
            assert!(
                !query_result.is_error.unwrap_or(false),
                "media-management mode should allow query tools",
            );

            let media_result = server
                .handle_call("add_series", None)
                .await
                .expect("a known tool should produce a result");
            assert!(
                !media_result.is_error.unwrap_or(false),
                "media-management mode should allow media-management tools",
            );

            let settings_result = server
                .handle_call("update_settings", None)
                .await
                .expect("a known tool should produce a result");
            assert!(
                settings_result.is_error.unwrap_or(false),
                "media-management mode should block settings tools",
            );
        }
    }

    mod list_tools_filtering {
        use super::*;

        fn categorized_three_tool_handler() -> MockHandler {
            MockHandler::with_categories(
                vec![
                    test_tool("list_series"),
                    test_tool("add_series"),
                    test_tool("update_settings"),
                ],
                vec![
                    ("list_series", ToolCategory::Query),
                    ("add_series", ToolCategory::MediaManagement),
                    ("update_settings", ToolCategory::Settings),
                ],
                vec!["done".into()],
            )
        }

        #[test]
        fn full_access_lists_all_tools() {
            let server = McpServer::new("test", "0.1.0", categorized_three_tool_handler());
            let tools = server.visible_tools();
            assert_eq!(
                tools.len(),
                3,
                "full-access mode should advertise all three tools",
            );
        }

        #[test]
        fn read_only_hides_non_query_tools() {
            let server =
                McpServer::new_read_only("test", "0.1.0", categorized_three_tool_handler());
            let tools = server.visible_tools();
            let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
            assert_eq!(
                names,
                vec!["list_series"],
                "read-only mode should only advertise query tools, got {names:?}",
            );
        }

        #[test]
        fn media_management_hides_settings_tools() {
            let server =
                McpServer::new_media_management("test", "0.1.0", categorized_three_tool_handler());
            let tools = server.visible_tools();
            let names: Vec<String> = tools.iter().map(|t| t.name.as_ref().to_string()).collect();
            assert_eq!(
                names.len(),
                2,
                "media-management mode should advertise query + media tools, got {names:?}",
            );
            assert!(
                names.contains(&"list_series".to_string()),
                "query tool should be listed, got {names:?}",
            );
            assert!(
                names.contains(&"add_series".to_string()),
                "media-management tool should be listed, got {names:?}",
            );
            assert!(
                !names.contains(&"update_settings".to_string()),
                "settings tool should NOT be listed, got {names:?}",
            );
        }
    }

    mod adversarial {
        use super::*;
        use std::sync::atomic::{AtomicBool, Ordering};

        /// A `ToolHandler` that tracks whether `call` was invoked, so tests can
        /// verify the handler is never reached when access mode blocks a tool.
        struct TrackingHandler {
            tool_defs: Vec<Tool>,
            categories: Vec<(&'static str, ToolCategory)>,
            called: Arc<AtomicBool>,
        }

        impl ToolHandler for TrackingHandler {
            fn tools(&self) -> Vec<Tool> {
                self.tool_defs.clone()
            }

            async fn call(
                &self,
                _name: &str,
                _arguments: Option<&Map<String, Value>>,
            ) -> ToolOutput {
                self.called.store(true, Ordering::SeqCst);
                ToolOutput::Ok(vec![ContentBlock::text("should not have been called")])
            }

            fn category(&self, name: &str) -> ToolCategory {
                self.categories
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map_or(ToolCategory::Query, |(_, c)| *c)
            }
        }

        #[tokio::test]
        async fn handler_is_not_invoked_when_blocked_by_access_mode() {
            let called = Arc::new(AtomicBool::new(false));
            let handler = TrackingHandler {
                tool_defs: vec![test_tool("update_settings")],
                categories: vec![("update_settings", ToolCategory::Settings)],
                called: called.clone(),
            };
            let server = McpServer::new_media_management("test", "0.1.0", handler);

            let result = server
                .handle_call("update_settings", None)
                .await
                .expect("a known tool should produce a result");

            assert!(
                result.is_error.unwrap_or(false),
                "a settings tool should be blocked in media-management mode",
            );
            assert!(
                !called.load(Ordering::SeqCst),
                "the handler must not be invoked when access mode blocks the tool",
            );
        }

        #[tokio::test]
        async fn error_message_contains_tool_name_and_mode() {
            let handler = MockHandler::with_categories(
                vec![test_tool("restart_service")],
                vec![("restart_service", ToolCategory::Settings)],
                vec!["restarted".into()],
            );
            let server = McpServer::new_media_management("test", "0.1.0", handler);

            let result = server
                .handle_call("restart_service", None)
                .await
                .expect("a known tool should produce a result");

            assert!(
                result.is_error.unwrap_or(false),
                "a settings tool should be blocked in media-management mode",
            );

            let error_text = result
                .content
                .first()
                .and_then(|c| c.as_text())
                .map_or("", |t| t.text.as_str());
            assert!(
                error_text.contains("restart_service"),
                "the error message should contain the blocked tool name, got: {error_text}",
            );
            assert!(
                error_text.contains("MediaManagement"),
                "the error message should mention the access mode, got: {error_text}",
            );
            assert!(
                error_text.contains("Settings"),
                "the error message should mention the tool category, got: {error_text}",
            );
        }

        #[tokio::test]
        async fn crafted_arguments_do_not_bypass_access_mode() {
            let handler = MockHandler::with_categories(
                vec![test_tool("update_settings")],
                vec![("update_settings", ToolCategory::Settings)],
                vec!["updated".into()],
            );
            let server = McpServer::new_media_management("test", "0.1.0", handler);

            let mut args = Map::new();
            args.insert("__override_mode__".into(), json!("FullAccess"));
            args.insert("force".into(), json!(true));

            let result = server
                .handle_call("update_settings", Some(&args))
                .await
                .expect("a known tool should produce a result");

            assert!(
                result.is_error.unwrap_or(false),
                "crafted arguments must not bypass the access mode check",
            );
        }

        #[tokio::test]
        async fn unknown_tool_is_rejected_before_access_mode_check() {
            let handler = MockHandler::success(vec![test_tool("list_series")], vec!["data".into()]);
            let server = McpServer::new_read_only("test", "0.1.0", handler);

            let error = server
                .handle_call("delete_everything", None)
                .await
                .expect_err("an unknown tool should produce METHOD_NOT_FOUND");

            assert_eq!(
                error.code,
                rmcp::model::ErrorCode::METHOD_NOT_FOUND,
                "unknown tools should return METHOD_NOT_FOUND regardless of access mode",
            );
        }

        #[tokio::test]
        async fn media_management_blocks_settings_but_allows_media_in_same_handler() {
            let handler = MockHandler::with_categories(
                vec![
                    test_tool("list_series"),
                    test_tool("add_series"),
                    test_tool("rotate_api_key"),
                ],
                vec![
                    ("list_series", ToolCategory::Query),
                    ("add_series", ToolCategory::MediaManagement),
                    ("rotate_api_key", ToolCategory::Settings),
                ],
                vec!["result".into()],
            );
            let server = McpServer::new_media_management("test", "0.1.0", handler);

            let list_result = server
                .handle_call("list_series", None)
                .await
                .expect("a known tool should produce a result");
            assert!(
                !list_result.is_error.unwrap_or(false),
                "query tool 'list_series' should be allowed in media-management mode",
            );

            let add_result = server
                .handle_call("add_series", None)
                .await
                .expect("a known tool should produce a result");
            assert!(
                !add_result.is_error.unwrap_or(false),
                "media-management tool 'add_series' should be allowed in media-management mode",
            );

            let rotate_result = server
                .handle_call("rotate_api_key", None)
                .await
                .expect("a known tool should produce a result");
            assert!(
                rotate_result.is_error.unwrap_or(false),
                "settings tool 'rotate_api_key' should be blocked in media-management mode",
            );
        }

        #[tokio::test]
        async fn read_only_blocks_media_management_tools() {
            let handler = MockHandler::with_categories(
                vec![test_tool("add_series")],
                vec![("add_series", ToolCategory::MediaManagement)],
                vec!["added".into()],
            );
            let server = McpServer::new_read_only("test", "0.1.0", handler);

            let result = server
                .handle_call("add_series", None)
                .await
                .expect("a known tool should produce a result");

            assert!(
                result.is_error.unwrap_or(false),
                "a media-management tool should be blocked in read-only mode",
            );

            let error_text = result
                .content
                .first()
                .and_then(|c| c.as_text())
                .map_or("", |t| t.text.as_str());
            assert!(
                error_text.contains("ReadOnly"),
                "the error should mention ReadOnly mode, got: {error_text}",
            );
            assert!(
                error_text.contains("MediaManagement"),
                "the error should mention the MediaManagement category, got: {error_text}",
            );
        }

        #[tokio::test]
        async fn full_access_allows_settings_tools() {
            let handler = MockHandler::with_categories(
                vec![test_tool("restart_service")],
                vec![("restart_service", ToolCategory::Settings)],
                vec!["restarted".into()],
            );
            let server = McpServer::new("test", "0.1.0", handler);

            let result = server
                .handle_call("restart_service", None)
                .await
                .expect("a known tool should produce a result");

            assert!(
                !result.is_error.unwrap_or(false),
                "full-access mode should allow settings tools",
            );
        }

        #[tokio::test]
        async fn empty_arguments_do_not_bypass_access_mode() {
            let handler = MockHandler::with_categories(
                vec![test_tool("update_settings")],
                vec![("update_settings", ToolCategory::Settings)],
                vec!["updated".into()],
            );
            let server = McpServer::new_media_management("test", "0.1.0", handler);

            let empty_args = Map::new();
            let result = server
                .handle_call("update_settings", Some(&empty_args))
                .await
                .expect("a known tool should produce a result");

            assert!(
                result.is_error.unwrap_or(false),
                "empty arguments must not bypass the access mode check",
            );
        }

        #[tokio::test]
        async fn null_valued_arguments_do_not_bypass_access_mode() {
            let handler = MockHandler::with_categories(
                vec![test_tool("update_settings")],
                vec![("update_settings", ToolCategory::Settings)],
                vec!["updated".into()],
            );
            let server = McpServer::new_media_management("test", "0.1.0", handler);

            let mut args = Map::new();
            args.insert("confirm".into(), Value::Null);

            let result = server
                .handle_call("update_settings", Some(&args))
                .await
                .expect("a known tool should produce a result");

            assert!(
                result.is_error.unwrap_or(false),
                "null-valued arguments must not bypass the access mode check",
            );
        }

        #[tokio::test]
        async fn uncategorized_tool_defaults_to_query_and_is_allowed_everywhere() {
            let handler = MockHandler::success(vec![test_tool("mystery_tool")], vec!["ok".into()]);
            let server = McpServer::new_read_only("test", "0.1.0", handler);

            let result = server
                .handle_call("mystery_tool", None)
                .await
                .expect("a known tool should produce a result");

            assert!(
                !result.is_error.unwrap_or(false),
                "an uncategorized tool defaults to Query and should be allowed in read-only mode",
            );
        }
    }

    mod get_info {
        use super::*;
        use rmcp::handler::server::ServerHandler;

        #[test]
        fn advertises_server_name_and_version() {
            let handler = MockHandler::success(vec![], vec![]);
            let server = McpServer::new("my-server", "2.0.0", handler);

            let info = server.get_info();

            assert_eq!(
                info.server_info.name, "my-server",
                "the server name should be advertised in get_info",
            );
            assert_eq!(
                info.server_info.version, "2.0.0",
                "the server version should be advertised in get_info",
            );
            assert!(
                info.capabilities.tools.is_some(),
                "the server should advertise tools capability",
            );
        }
    }

    mod stdio_auth_skip {
        use super::*;
        use mcparr_auth::StaticTokenAuthenticator;

        /// A freshly constructed server (the stdio path, where
        /// `with_auth`/`with_authenticator` are never called) must have zero
        /// authenticators. The `initialize` handshake checks
        /// `authenticators.is_empty()` and skips credential validation when
        /// true, so this is the property that makes stdio safe: even if the
        /// operator has auth env vars set, the server never attaches them.
        #[test]
        fn stdio_path_has_no_authenticators() {
            let handler = MockHandler::success(vec![], vec![]);
            let server = McpServer::new("test", "0.1.0", handler);

            assert_eq!(
                server.authenticator_count(),
                0,
                "a server constructed without with_auth/with_authenticator \
                 must have zero authenticators, so the initialize handshake \
                 will skip credential validation (the stdio-safe path)",
            );
        }

        /// Contrast: when an authenticator *is* attached (the HTTP path),
        /// `authenticator_count` must be non-zero, confirming that the guard
        /// would engage and credentials would be required.
        #[test]
        fn http_path_attaches_authenticator() {
            let handler = MockHandler::success(vec![], vec![]);
            let server = McpServer::new("test", "0.1.0", handler)
                .with_authenticator(StaticTokenAuthenticator::new("X-MCP-Token", "secret"));

            assert_eq!(
                server.authenticator_count(),
                1,
                "a server with a configured authenticator must report \
                 authenticator_count == 1, so the initialize handshake will \
                 require valid credentials",
            );
        }

        /// Verify that read-only and media-management constructors also start
        /// with zero authenticators — the stdio skip applies to all server
        /// modes, not just full-access.
        #[test]
        fn all_constructors_start_with_zero_authenticators() {
            let ro = McpServer::new_read_only("ro", "1.0", MockHandler::success(vec![], vec![]));
            let mm =
                McpServer::new_media_management("mm", "1.0", MockHandler::success(vec![], vec![]));

            assert_eq!(
                ro.authenticator_count(),
                0,
                "read-only servers must also start without authenticators",
            );
            assert_eq!(
                mm.authenticator_count(),
                0,
                "media-management servers must also start without authenticators",
            );
        }

        /// The `initialize` trait method guards credential validation on
        /// `requires_auth()`. The `delete !` mutant inverts the guard so
        /// authentication runs only when there are NO authenticators — making
        /// stdio (zero authenticators) spuriously require credentials and the
        /// HTTP path (one authenticator) skip them. These two tests pin both
        /// branches directly on the extracted helper.
        #[test]
        fn requires_auth_is_false_without_authenticators() {
            let handler = MockHandler::success(vec![], vec![]);
            let server = McpServer::new("test", "0.1.0", handler);
            assert!(
                !server.requires_auth(),
                "a server with no authenticators must not require auth (the stdio path), \
                 got requires_auth() == true",
            );
        }

        #[test]
        fn requires_auth_is_true_with_an_authenticator() {
            let handler = MockHandler::success(vec![], vec![]);
            let server = McpServer::new("test", "0.1.0", handler)
                .with_authenticator(StaticTokenAuthenticator::new("X-MCP-Token", "secret"));
            assert!(
                server.requires_auth(),
                "a server with a configured authenticator must require auth (the HTTP path), \
                 got requires_auth() == false",
            );
        }
    }
}
