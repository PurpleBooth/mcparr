//! Quick manual test: send initialize with _meta token to test_server via stdio.
use std::process::{Command, Stdio};
use std::io::Write;

fn main() {
    let mut child = Command::new("/var/home/billie/Code/mcparr/target/debug/examples/test_server")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("MCPARR_TRANSPORT", "stdio")
        .env("MCPARR_TOKEN_HEADER", "X-MCP-Token")
        .env("MCPARR_TOKEN_VALUE", "secret")
        .spawn()
        .expect("spawn");

    let stdin = child.stdin.as_mut().unwrap();
    // Send initialize with _meta containing the token
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1.0"},"_meta":{"X-MCP-Token":"secret"}}}"#;
    writeln!(stdin, "{}", init).unwrap();
    stdin.flush().unwrap();

    std::thread::sleep(std::time::Duration::from_secs(2));

    // Read stdout
    let output = child.stdout.take().unwrap();
    use std::io::Read;
    let mut buf = String::new();
    let mut reader = std::io::BufReader::new(output);
    // non-blocking read
    let _ = reader.read_to_string(&mut buf);
    println!("STDOUT: [{}]", buf);

    // Read stderr
    let mut err_buf = String::new();
    let mut err_reader = std::io::BufReader::new(child.stderr.take().unwrap());
    let _ = err_reader.read_to_string(&mut err_buf);
    println!("STDERR: [{}]", err_buf);

    let _ = child.kill();
}
