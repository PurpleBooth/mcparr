//! Shared `MCP` server traits and types used by the `mcparr` tool crates.
//!
//! The central abstraction is [`ToolHandler`], implemented by each
//! service-specific tool family in `mcparr-tools`. A handler advertises its
//! tools via [`ToolHandler::tools`] and dispatches incoming calls via
//! [`ToolHandler::call`].
//!
//! Each tool belongs to a [`ToolCategory`] — `Query`, `MediaManagement`, or
//! `Settings` — which the server checks against its [`AccessMode`] before
//! dispatching. See the [`AccessMode`] docs for which categories each mode
//! permits.
//!
//! [`McpServer`] wraps a [`ToolHandler`] and implements the `rmcp`
//! [`ServerHandler`](rmcp::handler::server::ServerHandler) trait, bridging
//! `MCP` `JSON-RPC` requests to tool invocations.

mod dispatch;

pub use dispatch::McpServer;

use mcparr_client::OAuthConfig;
use rmcp::model::{Content, Tool};

/// A tool handler that can be configured with an [`OAuthConfig`].
///
/// Every tool type in `mcparr-tools` implements this so that the shared
/// binary framework in `mcparr-bin` can apply `OAuth2` settings generically.
pub trait OAuthCapable {
    /// Consume `self` and return a new handler configured with `config`.
    #[must_use]
    fn with_oauth(self, config: OAuthConfig) -> Self;
}

/// The output of a [`ToolHandler::call`] invocation: a list of [`Content`]
/// blocks on success, or a list of [`Content`] blocks describing the error on
/// failure.
pub type ToolOutput = Result<Vec<Content>, Vec<Content>>;

/// The category a tool belongs to, used by [`McpServer`](dispatch::McpServer)
/// for access control.
///
/// Categories form a hierarchy: each mode permits the categories below it.
///
/// - [`ToolCategory::Query`] — read-only operations: list, status, queue.
/// - [`ToolCategory::MediaManagement`] — add, remove, search, and manage media
///   items, but not application settings.
/// - [`ToolCategory::Settings`] — change application configuration, restart
///   the service, rotate `API` keys, etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolCategory {
    /// Read-only: list series, check system status, view the download queue.
    Query,
    /// Media management: add/remove series, trigger searches, manage downloads.
    /// Does not include application settings changes.
    MediaManagement,
    /// Settings: change application configuration, restart, manage credentials.
    Settings,
}

/// The access mode a server operates in, determining which [`ToolCategory`]
/// values are permitted.
///
/// - [`AccessMode::ReadOnly`] — only [`ToolCategory::Query`].
/// - [`AccessMode::MediaManagement`] — [`ToolCategory::Query`] and
///   [`ToolCategory::MediaManagement`].
/// - [`AccessMode::FullAccess`] — all categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccessMode {
    /// Only query tools (list, status, queue) are permitted.
    ReadOnly,
    /// Query and media-management tools are permitted; settings changes are
    /// blocked.
    MediaManagement,
    /// All tools are permitted, including settings changes.
    FullAccess,
}

impl AccessMode {
    /// Returns `true` when `category` is permitted under this access mode.
    #[must_use]
    pub fn permits(self, category: ToolCategory) -> bool {
        match self {
            AccessMode::FullAccess => true,
            AccessMode::MediaManagement => category != ToolCategory::Settings,
            AccessMode::ReadOnly => category == ToolCategory::Query,
        }
    }
}

/// A dispatch trait that exposes a set of `MCP` tools.
///
/// Each implementor advertises zero or more tools (see [`ToolHandler::tools`])
/// and handles incoming tool invocations by name (see [`ToolHandler::call`]).
/// Tool arguments arrive as an optional `JSON` object map.
///
/// The [`ToolHandler::category`] method classifies each tool for access
/// control. The default implementation returns [`ToolCategory::Query`] (the
/// safest category) so that handlers that don't override it are allowed in
/// all modes.
pub trait ToolHandler: Send + Sync + 'static {
    /// Return the tool definitions this handler exposes.
    fn tools(&self) -> Vec<Tool>;

    /// Invoke the tool named `name`, passing the optional `arguments` map.
    ///
    /// Returns [`ToolOutput`] — `Ok` with result content on success, or `Err`
    /// with descriptive content on failure.
    fn call(
        &self,
        name: &str,
        arguments: Option<&serde_json::Map<String, serde_json::Value>>,
    ) -> impl Future<Output = ToolOutput> + Send;

    /// Classify the tool named `name` into a [`ToolCategory`] for access
    /// control.
    ///
    /// The default implementation returns [`ToolCategory::Query`] — the safest
    /// category — so that handlers that don't override it are allowed in all
    /// modes. Override this when the handler exposes media-management or
    /// settings tools.
    fn category(&self, _name: &str) -> ToolCategory {
        ToolCategory::Query
    }
}
