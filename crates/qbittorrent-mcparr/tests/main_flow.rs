//! End-to-end coverage for the `qbittorrent-mcparr` binary: `main` must actually
//! delegate to [`run_service`] with the `qBittorrent` service config rather
//! than doing nothing.
//!
//! The observable behaviour of a real `main` is the CLI it builds: the
//! `--help` output names the service and derives environment variables from
//! the `QBITTORRENT` prefix, and startup without a reachable upstream fails
//! instead of silently succeeding. These assertions kill mutation-testing
//! mutants that hollow `main` out to `Ok(())`.

use std::process::Command;

/// Run the compiled binary with the given arguments and a scrubbed
/// environment (no `QBITTORRENT_*` variables leaking in from the host).
fn run_binary(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_qbittorrent-mcparr"))
        .args(args)
        .env_remove("QBITTORRENT_URL")
        .env_remove("QBITTORRENT_USERNAME")
        .env_remove("QBITTORRENT_PASSWORD")
        .env_remove("QBITTORRENT_MODE")
        .output()
        .expect("the qbittorrent-mcparr binary should run")
}

#[test]
fn help_advertises_the_qbittorrent_service() {
    let output = run_binary(&["--help"]);
    assert!(
        output.status.success(),
        "--help should exit 0, stderr: {}",
        String::from_utf8_lossy(&output.stderr),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("qbittorrent-mcparr"),
        "--help should name the binary, got:\n{stdout}",
    );
    assert!(
        stdout.contains("BitTorrent client"),
        "--help should show the service description, got:\n{stdout}",
    );
    assert!(
        stdout.contains("QBITTORRENT_URL") && stdout.contains("QBITTORRENT_USERNAME"),
        "--help should derive env vars from the QBITTORRENT prefix, got:\n{stdout}",
    );
}

#[test]
fn startup_without_an_upstream_fails_instead_of_succeeding_silently() {
    // A hollowed-out `main` (Ok(())) would exit 0 here; the real one must
    // reject the missing/unreachable upstream.
    let output = run_binary(&[]);
    assert!(
        !output.status.success(),
        "starting with no --url should fail, stdout: {}",
        String::from_utf8_lossy(&output.stdout),
    );
}
