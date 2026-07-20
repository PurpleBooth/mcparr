//! End-to-end coverage for the `overseerr-mcparr` binary: `main` must actually
//! delegate to [`run_service`] with the `Overseerr` service config rather
//! than doing nothing.
//!
//! The observable behaviour of a real `main` is the CLI it builds: the
//! `--help` output names the service and derives environment variables from
//! the `OVERSEERR` prefix, and startup without a reachable upstream fails
//! instead of silently succeeding. These assertions kill mutation-testing
//! mutants that hollow `main` out to `Ok(())`.

use std::process::Command;

/// Run the compiled binary with the given arguments and a scrubbed
/// environment (no `OVERSEERR_*` variables leaking in from the host).
fn run_binary(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_overseerr-mcparr"))
        .args(args)
        .env_remove("OVERSEERR_URL")
        .env_remove("OVERSEERR_API_KEY")
        .env_remove("OVERSEERR_MODE")
        .output()
        .expect("the overseerr-mcparr binary should run")
}

#[test]
fn help_advertises_the_overseerr_service() {
    let output = run_binary(&["--help"]);
    assert!(
        output.status.success(),
        "--help should exit 0, stderr: {}",
        String::from_utf8_lossy(&output.stderr),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("overseerr-mcparr"),
        "--help should name the binary, got:\n{stdout}",
    );
    assert!(
        stdout.contains("Media request manager"),
        "--help should show the service description, got:\n{stdout}",
    );
    assert!(
        stdout.contains("OVERSEERR_URL") && stdout.contains("OVERSEERR_API_KEY"),
        "--help should derive env vars from the OVERSEERR prefix, got:\n{stdout}",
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
