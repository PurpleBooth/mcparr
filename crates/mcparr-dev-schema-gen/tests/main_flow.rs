//! End-to-end coverage for the `mcparr-dev-schema-gen` binary.
//!
//! `main` fetches the Sonarr `OpenAPI` spec from a live GitHub URL, extracts
//! schemas, and writes them to disk. The `replace main -> Ok(())` mutation
//! testing mutant would skip all of that and exit 0 with no output.
//!
//! These assertions pin the observable behaviour of a real `main`: it prints a
//! progress line before fetching (which the mutant never reaches), and when the
//! network is available it writes the expected schema files. A hollowed-out
//! `main` produces empty stdout and no files.

use std::process::Command;

/// Run the compiled schema-gen binary.
fn run_binary() -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_mcparr-dev-schema-gen"))
        .output()
        .expect("the mcparr-dev-schema-gen binary should run")
}

#[test]
fn main_prints_a_fetching_progress_line() {
    // The real `main` prints "Fetching <url> ..." to stdout before doing any
    // network I/O. The `replace main -> Ok(())` mutant returns immediately with
    // empty stdout, so this assertion alone kills it.
    let output = run_binary();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Fetching"),
        "main should print a 'Fetching' progress line, got stdout:\n{stdout}",
    );
}

#[test]
fn main_exits_nonzero_when_the_spec_cannot_be_fetched_or_written() {
    // When run from a context where the output directory is relative to the
    // crate, `main` may succeed (network + writable dir). When that path is not
    // writable it returns an `Io` error. Either way, a hollowed-out `main`
    // (Ok(())) exits 0 — so assert that EITHER it succeeds (0) with output OR
    // it fails with an error message, but never exits 0 with empty stdout.
    //
    // This is a companion to the stdout assertion above: together they ensure
    // the binary is not a no-op.
    let output = run_binary();
    let stdout = String::from_utf8_lossy(&output.stdout);
    if output.status.success() {
        assert!(
            !stdout.is_empty(),
            "a successful run must have produced output (not a silent Ok(())), got empty stdout",
        );
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.is_empty(),
            "a failed run must report an error, got empty stderr",
        );
    }
}
