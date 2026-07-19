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
use miette::Diagnostic;
use rmcp::model::{ContentBlock, Tool};
use thiserror::Error;

/// A tool handler that can be configured with an [`OAuthConfig`].
///
/// Every tool type in `mcparr-tools` implements this so that the shared
/// binary framework in `mcparr-bin` can apply `OAuth2` settings generically.
pub trait OAuthCapable {
    /// Consume `self` and return a new handler configured with `config`.
    #[must_use]
    fn with_oauth(self, config: OAuthConfig) -> Self;
}

/// The output of a [`ToolHandler::call`] invocation: a list of [`ContentBlock`]
/// blocks on success, or a list of [`ContentBlock`] blocks describing the error on
/// failure.
pub type ToolOutput = Result<Vec<ContentBlock>, Vec<ContentBlock>>;

/// The category a tool belongs to, used by [`McpServer`]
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

/// Parse errors raised when converting a string to an [`AccessMode`].
#[derive(Debug, Clone, PartialEq, Eq, Error, Diagnostic)]
#[error("invalid access mode '{input}': expected one of read-only, media-management, full")]
#[diagnostic(
    code(mcparr::access_mode::invalid),
    help(
        "valid values: read-only (or readonly), media-management (or media), full (or full-access, read-write, admin)"
    )
)]
pub struct AccessModeParseError {
    /// The input string that failed to parse.
    pub input: String,
}

impl std::str::FromStr for AccessMode {
    type Err = AccessModeParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "read-only" | "readonly" => Ok(AccessMode::ReadOnly),
            "media-management" | "media" => Ok(AccessMode::MediaManagement),
            "full" | "full-access" | "read-write" | "admin" => Ok(AccessMode::FullAccess),
            _ => Err(AccessModeParseError {
                input: s.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod access_mode_tests {
    use super::{AccessMode, AccessModeParseError};
    use std::str::FromStr;

    mod from_str {
        use super::*;

        #[test]
        fn parses_read_only() {
            let mode =
                AccessMode::from_str("read-only").expect("'read-only' should parse as ReadOnly");
            assert_eq!(mode, AccessMode::ReadOnly);
        }

        #[test]
        fn parses_readonly_without_hyphen() {
            let mode =
                AccessMode::from_str("readonly").expect("'readonly' should parse as ReadOnly");
            assert_eq!(mode, AccessMode::ReadOnly);
        }

        #[test]
        fn parses_media_management() {
            let mode = AccessMode::from_str("media-management")
                .expect("'media-management' should parse as MediaManagement");
            assert_eq!(mode, AccessMode::MediaManagement);
        }

        #[test]
        fn parses_media_short_alias() {
            let mode =
                AccessMode::from_str("media").expect("'media' should parse as MediaManagement");
            assert_eq!(mode, AccessMode::MediaManagement);
        }

        #[test]
        fn parses_full() {
            let mode = AccessMode::from_str("full").expect("'full' should parse as FullAccess");
            assert_eq!(mode, AccessMode::FullAccess);
        }

        #[test]
        fn parses_full_access_alias() {
            let mode = AccessMode::from_str("full-access")
                .expect("'full-access' should parse as FullAccess");
            assert_eq!(mode, AccessMode::FullAccess);
        }

        #[test]
        fn parses_read_write_alias() {
            let mode = AccessMode::from_str("read-write")
                .expect("'read-write' should parse as FullAccess");
            assert_eq!(mode, AccessMode::FullAccess);
        }

        #[test]
        fn parses_admin_alias() {
            let mode = AccessMode::from_str("admin").expect("'admin' should parse as FullAccess");
            assert_eq!(mode, AccessMode::FullAccess);
        }

        #[test]
        fn is_case_insensitive() {
            let mode = AccessMode::from_str("READ-ONLY")
                .expect("'READ-ONLY' should parse as ReadOnly (case-insensitive)");
            assert_eq!(mode, AccessMode::ReadOnly);
        }

        #[test]
        fn trims_surrounding_whitespace() {
            let mode = AccessMode::from_str("  read-only  ")
                .expect("'  read-only  ' should parse after trimming");
            assert_eq!(mode, AccessMode::ReadOnly);
        }

        #[test]
        fn rejects_unknown_mode() {
            let error =
                AccessMode::from_str("superuser").expect_err("'superuser' should fail to parse");
            assert_eq!(error.input, "superuser");
        }

        #[test]
        fn rejects_empty_string() {
            let error = AccessMode::from_str("").expect_err("empty string should fail to parse");
            assert_eq!(error.input, "");
        }

        #[test]
        fn does_not_silently_default_to_full_access_on_typo() {
            // Regression: previously, unknown mode strings silently fell
            // through to FullAccess. This test ensures a typo produces an
            // explicit error instead of granting full access.
            let result = AccessMode::from_str("read_only");
            assert!(
                result.is_err(),
                "a typo like 'read_only' (underscore) must NOT silently default to FullAccess",
            );
            assert_eq!(
                result.unwrap_err(),
                AccessModeParseError {
                    input: "read_only".to_string(),
                },
            );
        }
    }

    mod permits {
        use super::*;
        use crate::ToolCategory;

        #[test]
        fn full_access_permits_everything() {
            assert!(AccessMode::FullAccess.permits(ToolCategory::Query));
            assert!(AccessMode::FullAccess.permits(ToolCategory::MediaManagement));
            assert!(AccessMode::FullAccess.permits(ToolCategory::Settings));
        }

        #[test]
        fn read_only_permits_only_query() {
            assert!(AccessMode::ReadOnly.permits(ToolCategory::Query));
            assert!(!AccessMode::ReadOnly.permits(ToolCategory::MediaManagement));
            assert!(!AccessMode::ReadOnly.permits(ToolCategory::Settings));
        }

        #[test]
        fn media_management_permits_query_and_media_but_not_settings() {
            assert!(AccessMode::MediaManagement.permits(ToolCategory::Query));
            assert!(AccessMode::MediaManagement.permits(ToolCategory::MediaManagement));
            assert!(!AccessMode::MediaManagement.permits(ToolCategory::Settings));
        }
    }
}
