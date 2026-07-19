//! Print a flat listing of an MCP server's advertised tools.
//!
//! Reads newline-delimited JSON-RPC responses from stdin (the output of
//! piping an initialize + `tools/list` exchange into an mcparr binary) and
//! prints one line per tool:
//!
//! ```text
//! name (arg1, arg2) — description — required: arg1
//! ```

use std::io::{BufRead, stdin};

fn main() {
    for line in stdin().lock().lines() {
        let Ok(line) = line else { continue };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let Some(tools) = message
            .get("result")
            .and_then(|r| r.get("tools"))
            .and_then(serde_json::Value::as_array)
        else {
            continue;
        };
        for tool in tools {
            let schema = tool.get("inputSchema").unwrap_or(&serde_json::Value::Null);
            let mut args: Vec<&str> = schema
                .get("properties")
                .and_then(serde_json::Value::as_object)
                .map(|p| p.keys().map(String::as_str).collect())
                .unwrap_or_default();
            args.sort_unstable();
            let mut required: Vec<&str> = schema
                .get("required")
                .and_then(serde_json::Value::as_array)
                .map(|r| r.iter().filter_map(serde_json::Value::as_str).collect())
                .unwrap_or_default();
            required.sort_unstable();
            let arg_list = if args.is_empty() {
                String::new()
            } else {
                format!(" ({})", args.join(", "))
            };
            let req_note = if required.is_empty() {
                String::new()
            } else {
                format!(" — required: {}", required.join(", "))
            };
            let name = tool
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let description = tool
                .get("description")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            println!("{name}{arg_list} — {description}{req_note}");
        }
        return;
    }
    eprintln!("no tools/list response found on stdin");
    std::process::exit(1);
}
