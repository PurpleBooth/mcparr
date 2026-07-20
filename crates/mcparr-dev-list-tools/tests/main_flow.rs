//! End-to-end coverage for the `mcparr-dev-list-tools` binary: piping a
//! `tools/list` JSON-RPC response into stdin must print one line per tool.
//!
//! The `replace main with ()` mutant would print nothing and exit 0, so this
//! test fails under that mutant.

use std::io::Write;
use std::process::Command;

/// Run the compiled binary with the given stdin payload.
fn run_with_stdin(input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mcparr-dev-list-tools"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the binary should spawn");
    child
        .stdin
        .as_mut()
        .expect("stdin should be piped")
        .write_all(input.as_bytes())
        .expect("stdin write should succeed");
    child
        .wait_with_output()
        .expect("the binary should produce output")
}

#[test]
fn prints_tool_names_from_tools_list_response() {
    let input = r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"episodes","description":"List episodes","inputSchema":{"type":"object","properties":{"seriesId":{"type":"integer"}},"required":["seriesId"]}}]}}"#;
    let output = run_with_stdin(input);

    assert!(
        output.status.success(),
        "the binary should exit 0 with valid input, stderr: {}",
        String::from_utf8_lossy(&output.stderr),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("episodes"),
        "the output should contain the tool name 'episodes', got:\n{stdout}",
    );
    assert!(
        stdout.contains("List episodes"),
        "the output should contain the tool description, got:\n{stdout}",
    );
    assert!(
        stdout.contains("required: seriesId"),
        "the output should note the required argument, got:\n{stdout}",
    );
}

#[test]
fn exits_nonzero_when_no_tools_list_response_is_found() {
    let output = run_with_stdin("garbage\n");
    assert!(
        !output.status.success(),
        "the binary should exit non-zero when no tools/list response is found",
    );
}
