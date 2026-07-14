//! Integration tests for stdio, HTTP, and HTTPS transports.
//!
//! Each test spawns the `test_server` example binary (configured via
//! environment variables) and exercises the MCP JSON-RPC protocol over the
//! selected transport.  Readiness is polled via TCP connect — no fixed sleeps.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use futures::StreamExt;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// MCP protocol version advertised by the server (matches `dispatch.rs`).
const PROTOCOL_VERSION: &str = "2024-11-05";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Resolve the path to the compiled `test_server` example binary.
///
/// Integration-test executables live in `target/<profile>/deps/`; climbing two
/// parents yields `target/<profile>/`, where example binaries are placed under
/// `examples/`.
fn example_bin() -> PathBuf {
    let exe = std::env::current_exe().expect("current_exe should be available");
    exe.parent()
        .expect("test exe should have a parent dir")
        .parent()
        .expect("deps dir should have a parent dir")
        .join("examples")
        .join("test_server")
}

/// Allocate a free TCP port by briefly binding to port 0.
#[cfg(feature = "http")]
fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("should bind to 127.0.0.1:0");
    let port = listener
        .local_addr()
        .expect("should have a local address")
        .port();
    drop(listener);
    port
}

/// Poll until a TCP connection to `addr` succeeds.
///
/// Uses `yield_now` between attempts — never calls `sleep`.
#[cfg(feature = "http")]
async fn wait_for_ready(addr: &str) {
    let connected = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            if tokio::net::TcpStream::connect(addr).await.is_ok() {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert!(
        connected.is_ok(),
        "server at {addr} did not become ready within 15 s"
    );
}

/// Build a JSON-RPC `initialize` request string.
fn init_request(id: i64, meta: Option<Value>) -> String {
    let mut params = json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": { "name": "test-client", "version": "1.0.0" }
    });
    if let Some(m) = meta {
        params["_meta"] = m;
    }
    json!({ "jsonrpc": "2.0", "id": id, "method": "initialize", "params": params }).to_string()
}

/// Build a JSON-RPC `notifications/initialized` notification string.
fn initialized_notification() -> String {
    json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string()
}

/// Build a JSON-RPC `tools/list` request string.
fn tools_list_request(id: i64) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/list" }).to_string()
}

/// Read from an SSE response stream until the first JSON-RPC message is found.
///
/// The rmcp Streamable HTTP transport wraps every response in an SSE stream
/// that stays open via keep-alive pings, so `Response::text()` would block
/// indefinitely.  Instead we consume `bytes_stream()` incrementally, scanning
/// each chunk for a `data:` line containing valid JSON with a `jsonrpc` field.
#[cfg(feature = "http")]
async fn read_first_jsonrpc_event(resp: reqwest::Response) -> Value {
    let mut stream = resp.bytes_stream();
    let mut buf = String::new();

    let found = tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.expect("SSE stream should not error");
            buf.push_str(&String::from_utf8_lossy(&chunk));
            for line in buf.lines() {
                if let Some(data) = line.trim().strip_prefix("data:")
                    && let Ok(v) = serde_json::from_str::<Value>(data.trim())
                    && v.get("jsonrpc").is_some()
                {
                    return v;
                }
            }
        }
        panic!("SSE stream ended without a JSON-RPC message; buffered:\n{buf}");
    })
    .await;
    found.expect("timeout waiting for SSE JSON-RPC message")
}

// ---------------------------------------------------------------------------
// stdio
// ---------------------------------------------------------------------------

mod stdio_tests {
    use super::*;

    /// Spawn the `test_server` binary in stdio mode and return handles to its
    /// stdin / stdout pipes.
    fn spawn_stdio(
        extra_env: &[(&str, &str)],
    ) -> (
        tokio::process::Child,
        tokio::process::ChildStdin,
        tokio::process::ChildStdout,
    ) {
        let mut cmd = tokio::process::Command::new(example_bin());
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("MCPARR_TRANSPORT", "stdio");
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("should spawn test_server (stdio)");

        let stdin = child.stdin.take().expect("child should have stdin pipe");
        let stdout = child.stdout.take().expect("child should have stdout pipe");
        (child, stdin, stdout)
    }

    #[tokio::test]
    async fn initializes_and_lists_tools() {
        let (mut child, mut stdin, stdout) = spawn_stdio(&[]);
        let mut lines = BufReader::new(stdout).lines();

        // initialize
        stdin
            .write_all(format!("{}\n", init_request(1, None)).as_bytes())
            .await
            .expect("write initialize");
        stdin.flush().await.expect("flush");

        let init_line = tokio::time::timeout(Duration::from_secs(10), lines.next_line())
            .await
            .expect("timeout waiting for initialize response")
            .expect("stdout closed")
            .expect("read error");
        let init: Value =
            serde_json::from_str(&init_line).expect("initialize response should be JSON");
        assert_eq!(init["id"], 1, "initialize response id should match");
        assert!(
            init["result"]["serverInfo"].is_object(),
            "initialize should return server info, got: {init}"
        );

        // notifications/initialized (no response expected)
        stdin
            .write_all(format!("{}\n", initialized_notification()).as_bytes())
            .await
            .expect("write initialized");
        stdin.flush().await.expect("flush");

        // tools/list
        stdin
            .write_all(format!("{}\n", tools_list_request(2)).as_bytes())
            .await
            .expect("write tools/list");
        stdin.flush().await.expect("flush");

        let list_line = tokio::time::timeout(Duration::from_secs(10), lines.next_line())
            .await
            .expect("timeout waiting for tools/list response")
            .expect("stdout closed")
            .expect("read error");
        let list: Value =
            serde_json::from_str(&list_line).expect("tools/list response should be JSON");
        assert_eq!(list["id"], 2, "tools/list response id should match");
        let tools = list["result"]["tools"]
            .as_array()
            .expect("tools/list should return a tools array");
        assert!(!tools.is_empty(), "server should expose at least one tool");

        let _ = child.kill().await;
    }

    #[tokio::test]
    async fn rejects_initialize_without_auth_token() {
        let (mut child, mut stdin, stdout) = spawn_stdio(&[
            ("MCPARR_TOKEN_HEADER", "X-MCP-Token"),
            ("MCPARR_TOKEN_VALUE", "secret"),
        ]);
        let mut lines = BufReader::new(stdout).lines();

        // initialize WITHOUT the required auth token
        stdin
            .write_all(format!("{}\n", init_request(1, None)).as_bytes())
            .await
            .expect("write initialize");
        stdin.flush().await.expect("flush");

        let line = tokio::time::timeout(Duration::from_secs(10), lines.next_line())
            .await
            .expect("timeout waiting for response")
            .expect("stdout closed")
            .expect("read error");
        let resp: Value = serde_json::from_str(&line).expect("response should be JSON");
        assert!(
            resp.get("error").is_some(),
            "initialize without auth should return an error, got: {resp}"
        );
        assert_eq!(
            resp["error"]["code"], -32602,
            "auth failure should be invalid_params (-32602)"
        );

        let _ = child.kill().await;
    }

    #[tokio::test]
    async fn accepts_initialize_with_valid_auth_token() {
        let (mut child, mut stdin, stdout) = spawn_stdio(&[
            ("MCPARR_TOKEN_HEADER", "X-MCP-Token"),
            ("MCPARR_TOKEN_VALUE", "secret"),
        ]);
        let mut lines = BufReader::new(stdout).lines();

        // initialize WITH the required auth token in _meta
        let meta = json!({ "X-MCP-Token": "secret" });
        stdin
            .write_all(format!("{}\n", init_request(1, Some(meta))).as_bytes())
            .await
            .expect("write initialize");
        stdin.flush().await.expect("flush");

        let line = tokio::time::timeout(Duration::from_secs(10), lines.next_line())
            .await
            .expect("timeout waiting for response")
            .expect("stdout closed")
            .expect("read error");
        let resp: Value = serde_json::from_str(&line).expect("response should be JSON");
        assert!(
            resp.get("result").is_some(),
            "initialize with valid auth should succeed, got: {resp}"
        );

        let _ = child.kill().await;
    }
}

// ---------------------------------------------------------------------------
// HTTP
// ---------------------------------------------------------------------------

#[cfg(feature = "http")]
mod http_tests {
    use super::*;

    fn spawn_server(addr: &str, extra_env: &[(&str, &str)]) -> tokio::process::Child {
        let mut cmd = tokio::process::Command::new(example_bin());
        cmd.stderr(Stdio::piped())
            .env("MCPARR_TRANSPORT", "http")
            .env("MCPARR_BIND", addr);
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd.spawn().expect("should spawn test_server (http)")
    }

    fn mcp_headers() -> reqwest::header::HeaderMap {
        let mut h = reqwest::header::HeaderMap::new();
        h.insert(
            reqwest::header::ACCEPT,
            "application/json, text/event-stream"
                .parse()
                .expect("static header value"),
        );
        h.insert(
            reqwest::header::CONTENT_TYPE,
            "application/json".parse().expect("static header value"),
        );
        h
    }

    #[tokio::test]
    async fn initializes_and_lists_tools() {
        let port = free_port();
        let addr = format!("127.0.0.1:{port}");
        let mut child = spawn_server(&addr, &[]);
        wait_for_ready(&addr).await;

        let client = reqwest::Client::new();
        let url = format!("http://{addr}/mcp");

        // initialize
        let resp = client
            .post(&url)
            .headers(mcp_headers())
            .body(init_request(1, None))
            .send()
            .await
            .expect("initialize request should succeed");
        assert_eq!(
            resp.status(),
            reqwest::StatusCode::OK,
            "initialize should return 200"
        );
        let session_id = resp
            .headers()
            .get("mcp-session-id")
            .expect("initialize response should include Mcp-Session-Id")
            .to_str()
            .expect("session id should be valid UTF-8")
            .to_string();

        let init = read_first_jsonrpc_event(resp).await;
        assert!(
            init["result"]["serverInfo"].is_object(),
            "initialize should return server info, got: {init}"
        );

        // notifications/initialized → 202 Accepted
        let notif_resp = client
            .post(&url)
            .header("Accept", "application/json, text/event-stream")
            .header("Content-Type", "application/json")
            .header("mcp-session-id", &session_id)
            .header("MCP-Protocol-Version", PROTOCOL_VERSION)
            .body(initialized_notification())
            .send()
            .await
            .expect("initialized notification should succeed");
        assert!(
            notif_resp.status().is_success(),
            "initialized notification should succeed, got {}",
            notif_resp.status()
        );

        // tools/list
        let list_resp = client
            .post(&url)
            .headers(mcp_headers())
            .header("mcp-session-id", &session_id)
            .header("MCP-Protocol-Version", PROTOCOL_VERSION)
            .body(tools_list_request(2))
            .send()
            .await
            .expect("tools/list request should succeed");

        let list = read_first_jsonrpc_event(list_resp).await;
        assert_eq!(list["id"], 2, "tools/list response id should match");
        let tools = list["result"]["tools"]
            .as_array()
            .expect("tools/list should return a tools array");
        assert!(!tools.is_empty(), "server should expose at least one tool");

        let _ = child.kill().await;
    }

    #[tokio::test]
    async fn rejects_initialize_without_auth_token() {
        let port = free_port();
        let addr = format!("127.0.0.1:{port}");
        let mut child = spawn_server(
            &addr,
            &[
                ("MCPARR_TOKEN_HEADER", "X-MCP-Token"),
                ("MCPARR_TOKEN_VALUE", "secret"),
            ],
        );
        wait_for_ready(&addr).await;

        let client = reqwest::Client::new();
        let resp = client
            .post(format!("http://{addr}/mcp"))
            .headers(mcp_headers())
            .body(init_request(1, None))
            .send()
            .await
            .expect("initialize request should succeed");

        let result = read_first_jsonrpc_event(resp).await;
        assert!(
            result.get("error").is_some(),
            "initialize without auth should return an error, got: {result}"
        );
        assert_eq!(
            result["error"]["code"], -32602,
            "auth failure should be invalid_params (-32602)"
        );

        let _ = child.kill().await;
    }
}

// ---------------------------------------------------------------------------
// HTTPS
// ---------------------------------------------------------------------------

#[cfg(feature = "tls")]
mod https_tests {
    use super::*;
    use rcgen::{CertifiedKey, generate_simple_self_signed};

    /// Generate a self-signed certificate and key, writing them to temporary
    /// files.  Returns `(cert_path, key_path)`.
    fn self_signed_cert() -> (PathBuf, PathBuf) {
        let CertifiedKey { cert, signing_key } =
            generate_simple_self_signed(vec!["localhost".to_string(), "127.0.0.1".to_string()])
                .expect("should generate self-signed certificate");

        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time should be valid")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mcparr-https-{nanos}"));
        std::fs::create_dir_all(&dir).expect("should create temp cert dir");

        let cert_path = dir.join("cert.pem");
        let key_path = dir.join("key.pem");
        std::fs::write(&cert_path, cert.pem()).expect("should write cert.pem");
        std::fs::write(&key_path, signing_key.serialize_pem()).expect("should write key.pem");
        (cert_path, key_path)
    }

    #[tokio::test]
    async fn initializes_and_lists_tools() {
        let (cert_path, key_path) = self_signed_cert();
        let port = free_port();
        let addr = format!("127.0.0.1:{port}");

        let mut child = tokio::process::Command::new(example_bin())
            .stderr(Stdio::piped())
            .env("MCPARR_TRANSPORT", "https")
            .env("MCPARR_BIND", &addr)
            .env("MCPARR_TLS_CERT", &cert_path)
            .env("MCPARR_TLS_KEY", &key_path)
            .spawn()
            .expect("should spawn test_server (https)");
        wait_for_ready(&addr).await;

        let client = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .expect("should build reqwest client with danger_accept_invalid");
        let url = format!("https://{addr}/mcp");

        // initialize
        let resp = client
            .post(&url)
            .header("Accept", "application/json, text/event-stream")
            .header("Content-Type", "application/json")
            .body(init_request(1, None))
            .send()
            .await
            .expect("initialize over HTTPS should succeed");
        assert_eq!(
            resp.status(),
            reqwest::StatusCode::OK,
            "initialize should return 200"
        );
        let session_id = resp
            .headers()
            .get("mcp-session-id")
            .expect("initialize response should include Mcp-Session-Id")
            .to_str()
            .expect("session id should be valid UTF-8")
            .to_string();

        let init = read_first_jsonrpc_event(resp).await;
        assert!(
            init["result"]["serverInfo"].is_object(),
            "initialize should return server info over HTTPS, got: {init}"
        );

        // notifications/initialized
        let notif_resp = client
            .post(&url)
            .header("Accept", "application/json, text/event-stream")
            .header("Content-Type", "application/json")
            .header("mcp-session-id", &session_id)
            .header("MCP-Protocol-Version", PROTOCOL_VERSION)
            .body(initialized_notification())
            .send()
            .await
            .expect("initialized notification should succeed");
        assert!(
            notif_resp.status().is_success(),
            "initialized notification should succeed, got {}",
            notif_resp.status()
        );

        // tools/list
        let list_resp = client
            .post(&url)
            .header("Accept", "application/json, text/event-stream")
            .header("Content-Type", "application/json")
            .header("mcp-session-id", &session_id)
            .header("MCP-Protocol-Version", PROTOCOL_VERSION)
            .body(tools_list_request(2))
            .send()
            .await
            .expect("tools/list request should succeed");

        let list = read_first_jsonrpc_event(list_resp).await;
        assert_eq!(list["id"], 2, "tools/list response id should match");
        let tools = list["result"]["tools"]
            .as_array()
            .expect("tools/list should return a tools array");
        assert!(
            !tools.is_empty(),
            "server should expose at least one tool over HTTPS"
        );

        let _ = child.kill().await;
    }

    #[tokio::test]
    async fn rejects_initialize_without_auth_token() {
        let (cert_path, key_path) = self_signed_cert();
        let port = free_port();
        let addr = format!("127.0.0.1:{port}");

        let mut child = tokio::process::Command::new(example_bin())
            .stderr(Stdio::piped())
            .env("MCPARR_TRANSPORT", "https")
            .env("MCPARR_BIND", &addr)
            .env("MCPARR_TLS_CERT", &cert_path)
            .env("MCPARR_TLS_KEY", &key_path)
            .env("MCPARR_TOKEN_HEADER", "X-MCP-Token")
            .env("MCPARR_TOKEN_VALUE", "secret")
            .spawn()
            .expect("should spawn test_server (https)");
        wait_for_ready(&addr).await;

        let client = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .expect("should build reqwest client");

        let resp = client
            .post(format!("https://{addr}/mcp"))
            .header("Accept", "application/json, text/event-stream")
            .header("Content-Type", "application/json")
            .body(init_request(1, None))
            .send()
            .await
            .expect("initialize request should succeed");

        let result = read_first_jsonrpc_event(resp).await;
        assert!(
            result.get("error").is_some(),
            "initialize without auth should return an error, got: {result}"
        );
        assert_eq!(
            result["error"]["code"], -32602,
            "auth failure should be invalid_params (-32602)"
        );

        let _ = child.kill().await;
    }
}
