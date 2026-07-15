//! Service-specific `MCP` tool definitions wrapping the typed clients from
//! [`mcparr_client`].
//!
//! Each tool family implements [`ToolHandler`] from [`mcparr_server`] and
//! exposes the underlying `HTTP` client methods as individual `MCP` tools.
//! Query tools take no arguments — all configuration (base `URL`, credentials,
//! `API` keys) is supplied at construction time. Operational tools accept
//! arguments (e.g. a series title or torrent hash). All tools return
//! serialised `JSON` as a single [`rmcp::model::Content`] text block.
//!
//! [`ToolHandler`]: mcparr_server::ToolHandler

mod bazarr;
mod kapowarr;
mod lazylibrarian;
mod mylar;
mod nzbget;
mod overseerr;
mod qbittorrent;
mod sabnzbd;
mod servarr;

pub use bazarr::BazarrTools;
pub use kapowarr::KapowarrTools;
pub use lazylibrarian::LazyLibrarianTools;
pub use mylar::MylarTools;
pub use nzbget::NzbgetTools;
pub use overseerr::OverseerrTools;
pub use qbittorrent::QbittorrentTools;
pub use sabnzbd::SabnzbdTools;
pub use servarr::ServarrTools;

use mcparr_server::OAuthCapable;

// Implement `OAuthCapable` for each tool type by delegating to the existing
// inherent `with_oauth` method. This lets the shared binary framework in
// `mcparr-bin` apply OAuth2 settings generically without depending on
// `mcparr-tools` directly.
impl OAuthCapable for BazarrTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for KapowarrTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for LazyLibrarianTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for MylarTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for NzbgetTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for OverseerrTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for QbittorrentTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for SabnzbdTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}
impl OAuthCapable for ServarrTools {
    fn with_oauth(self, config: mcparr_client::OAuthConfig) -> Self {
        self.with_oauth(config)
    }
}

use std::fmt::Display;
use std::sync::Arc;

use rmcp::model::{Content, Tool, ToolAnnotations};
use serde::Serialize;
use serde_json::{Map, Value};
/// An empty `JSON` schema describing a tool that accepts no arguments:
/// `{ "type": "object", "properties": {} }`.
fn empty_input_schema() -> Arc<Map<String, Value>> {
    let mut map = Map::new();
    map.insert("type".to_string(), Value::String("object".to_string()));
    map.insert("properties".to_string(), Value::Object(Map::new()));
    Arc::new(map)
}

/// A `JSON` schema for a tool that accepts a single required string argument
/// with the given `arg_name`.
fn string_arg_schema(arg_name: &str, description: &str) -> Arc<Map<String, Value>> {
    let mut map = Map::new();
    map.insert("type".to_string(), Value::String("object".to_string()));
    let mut props = Map::new();
    let mut prop = Map::new();
    prop.insert("type".to_string(), Value::String("string".to_string()));
    prop.insert(
        "description".to_string(),
        Value::String(description.to_string()),
    );
    props.insert(arg_name.to_string(), Value::Object(prop));
    map.insert("properties".to_string(), Value::Object(props));
    map.insert(
        "required".to_string(),
        Value::Array(vec![Value::String(arg_name.to_string())]),
    );
    Arc::new(map)
}

/// Build a [`Tool`] with the given `name` and `description`, using an empty
/// input schema and marking it as read-only (these tools only query the
/// upstream service; they never mutate state).
fn no_arg_tool(name: &str, description: &str) -> Tool {
    let mut tool = Tool::new(
        name.to_string(),
        description.to_string(),
        empty_input_schema(),
    );
    let mut annotations = ToolAnnotations::default();
    annotations.read_only_hint = Some(true);
    tool.annotations = Some(annotations);
    tool
}

/// Build a [`Tool`] with the given `name` and `description`, using an empty
/// input schema but **not** marked as read-only. Used for parameterless tools
/// that mutate the upstream service (e.g. purge, restart).
fn no_arg_mut_tool(name: &str, description: &str) -> Tool {
    Tool::new(
        name.to_string(),
        description.to_string(),
        empty_input_schema(),
    )
}

/// Build a [`Tool`] with the given `name`, `description`, and a single required
/// string argument. Not marked as read-only (these tools mutate the upstream
/// service).
fn arg_tool(name: &str, description: &str, arg_name: &str, arg_desc: &str) -> Tool {
    Tool::new(
        name.to_string(),
        description.to_string(),
        string_arg_schema(arg_name, arg_desc),
    )
}

/// Serialise `value` into a single-element [`Vec`] containing a text
/// [`Content`] block, suitable for returning from
/// [`ToolHandler::call`](mcparr_server::ToolHandler::call) on success.
fn json_content<T>(value: &T) -> Vec<Content>
where
    T: Serialize,
{
    let text = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string());
    vec![Content::text(text)]
}

/// Convert a domain value into a `JSON` [`Content`] block by first mapping it
/// to a serialisable `DTO` representation.
///
/// This is the serialization boundary between the pure domain layer (which has
/// no `serde` derives) and the `MCP` transport layer. The `to_dto` closure
/// converts the domain value to a `DTO` that implements [`Serialize`], which
/// is then serialised to `JSON` text.
fn domain_content<D, T, F>(domain: D, to_dto: F) -> Vec<Content>
where
    T: Serialize,
    F: FnOnce(D) -> T,
{
    let dto = to_dto(domain);
    json_content(&dto)
}

/// Wrap an error message in a single-element [`Vec`] containing a text
/// [`Content`] block, suitable for returning from
/// [`ToolHandler::call`](mcparr_server::ToolHandler::call) as a tool-level
/// error.
fn err_content<E>(error: &E) -> Vec<Content>
where
    E: Display + ?Sized,
{
    vec![Content::text(error.to_string())]
}

/// Convert a `Result<Value, ClientError>` into a [`ToolOutput`] by either
/// serialising the value to `JSON` text content or wrapping the error message.
///
/// This is the shared helper used by all three tool handlers for endpoints that
/// pass the raw upstream `JSON` through to the `MCP` client.
pub(crate) fn json_result(
    result: Result<serde_json::Value, mcparr_client::ClientError>,
) -> Result<Vec<Content>, Vec<Content>> {
    match result {
        Ok(v) => Ok(json_content(&v)),
        Err(e) => Err(err_content(&e)),
    }
}

/// Extract a required string argument from the optional `JSON` arguments map.
///
/// # Errors
///
/// Returns an error content vector if the argument is missing or not a string.
fn require_string_arg(
    arguments: Option<&Map<String, Value>>,
    arg_name: &str,
) -> Result<String, Vec<Content>> {
    let args = arguments
        .ok_or_else(|| err_content(&format!("missing required argument: '{arg_name}'")))?;
    let value = args
        .get(arg_name)
        .ok_or_else(|| err_content(&format!("missing required argument: '{arg_name}'")))?;
    let s = value
        .as_str()
        .ok_or_else(|| err_content(&format!("argument '{arg_name}' must be a string")))?;
    Ok(s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod empty_input_schema {
        use super::*;

        #[test]
        fn returns_a_schema_with_type_object() {
            let schema = empty_input_schema();
            assert_eq!(
                schema.get("type").and_then(|v| v.as_str()),
                Some("object"),
                "the schema type should be 'object'",
            );
        }

        #[test]
        fn returns_a_schema_with_empty_properties() {
            let schema = empty_input_schema();
            let props = schema
                .get("properties")
                .and_then(|v| v.as_object())
                .expect("the schema should have a 'properties' object");
            assert!(
                props.is_empty(),
                "the properties object should be empty for a no-arg tool",
            );
        }
    }

    mod string_arg_schema {
        use super::*;

        #[test]
        fn includes_the_argument_name_in_required() {
            let schema = string_arg_schema("url", "The URL");
            let required = schema
                .get("required")
                .and_then(|v| v.as_array())
                .expect("the schema should have a 'required' array");
            assert_eq!(
                required.len(),
                1,
                "there should be exactly one required field",
            );
            assert_eq!(
                required[0].as_str(),
                Some("url"),
                "the required field should be the argument name",
            );
        }

        #[test]
        fn includes_the_argument_description_in_properties() {
            let schema = string_arg_schema("hash", "The torrent hash");
            let prop = schema
                .get("properties")
                .and_then(|v| v.get("hash"))
                .and_then(|v| v.as_object())
                .expect("the schema should have a property for 'hash'");
            assert_eq!(
                prop.get("type").and_then(|v| v.as_str()),
                Some("string"),
                "the property type should be 'string'",
            );
            assert_eq!(
                prop.get("description").and_then(|v| v.as_str()),
                Some("The torrent hash"),
                "the property description should match the input",
            );
        }
    }

    mod arg_tool {
        use super::*;

        #[test]
        fn sets_the_tool_name_and_description() {
            let tool = arg_tool("add_torrent", "Add a torrent.", "url", "The magnet link");
            assert_eq!(
                tool.name.as_ref(),
                "add_torrent",
                "the tool name should match the input",
            );
            assert!(
                tool.description
                    .as_ref()
                    .is_some_and(|d| d.contains("Add a torrent")),
                "the tool description should match the input",
            );
        }

        #[test]
        fn does_not_mark_the_tool_as_read_only() {
            let tool = arg_tool("delete", "Delete.", "id", "The ID");
            assert!(
                tool.annotations.is_none(),
                "arg_tool should NOT set annotations (no read_only_hint for mutating tools)",
            );
        }
    }

    mod no_arg_mut_tool {
        use super::*;

        #[test]
        fn sets_the_tool_name() {
            let tool = no_arg_mut_tool("purge_queue", "Purge the queue.");
            assert_eq!(
                tool.name.as_ref(),
                "purge_queue",
                "the tool name should match the input",
            );
        }

        #[test]
        fn does_not_mark_the_tool_as_read_only() {
            let tool = no_arg_mut_tool("restart", "Restart the service.");
            assert!(
                tool.annotations.is_none(),
                "no_arg_mut_tool should NOT set annotations (it mutates the upstream)",
            );
        }
    }

    mod no_arg_tool {
        use super::*;

        #[test]
        fn marks_the_tool_as_read_only() {
            let tool = no_arg_tool("list", "List stuff.");
            let annotations = tool
                .annotations
                .as_ref()
                .expect("no_arg_tool should set annotations");
            assert_eq!(
                annotations.read_only_hint,
                Some(true),
                "no_arg_tool should set read_only_hint to Some(true)",
            );
        }
    }

    mod require_string_arg {
        use super::*;

        #[test]
        fn returns_the_value_when_present_and_string() {
            let mut args = Map::new();
            args.insert(
                "url".to_string(),
                Value::String("http://example.com".to_string()),
            );
            let result = require_string_arg(Some(&args), "url");
            assert_eq!(
                result.expect("a present string arg should succeed"),
                "http://example.com",
                "the returned value should match the input",
            );
        }

        #[test]
        fn returns_error_when_arguments_are_none() {
            let result = require_string_arg(None, "url");
            assert!(result.is_err(), "missing arguments should produce an error");
        }

        #[test]
        fn returns_error_when_key_is_missing() {
            let args = Map::new();
            let result = require_string_arg(Some(&args), "url");
            assert!(result.is_err(), "a missing key should produce an error");
        }

        #[test]
        fn returns_error_when_value_is_not_a_string() {
            let mut args = Map::new();
            args.insert("url".to_string(), Value::Number(42.into()));
            let result = require_string_arg(Some(&args), "url");
            assert!(
                result.is_err(),
                "a non-string value should produce an error",
            );
        }

        #[test]
        fn returns_exact_value_not_a_constant() {
            let mut args = Map::new();
            args.insert(
                "hash".to_string(),
                Value::String("abc123def456".to_string()),
            );
            let result = require_string_arg(Some(&args), "hash");
            assert_eq!(
                result.expect("a present string arg should succeed"),
                "abc123def456",
                "the returned value must be the exact input, not a placeholder",
            );
        }
    }
}
