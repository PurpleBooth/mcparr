//! End-to-end coverage for the `bazarr-docs-helper` binary: `main` must
//! actually start a container, poll for health, download the API docs, and
//! write them to the output file.
//!
//! Every external effect goes through a `docker` executable, so the tests put
//! a fake `docker` script on `PATH` and assert on the artifacts the binary
//! produces. This kills mutation-testing mutants that hollow `main` out to
//! `Ok(())` — with a stubbed-out `main` no output file would ever appear.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Render the fake `docker` script into `bin_dir` and return the directory
/// that must be prepended to `PATH`.
///
/// `healthy` controls whether the health check reports `HTTP` 200. All
/// invocations are appended to `<log_dir>/calls.log`, and `docker exec … curl`
/// against a docs endpoint emits a minimal `Swagger` document.
fn install_fake_docker(dir: &Path, healthy: bool) {
    let bin_dir = dir.join("bin");
    fs::create_dir_all(&bin_dir).expect("fake bin dir should be creatable");

    let health_code = if healthy { "200" } else { "500" };
    let script = format!(
        r#"#!/bin/sh
log="{}"
echo "$*" >> "$log"
case "$*" in
  *"api/system/status"*) printf '{health_code}' ;;
  *"/api/swagger.json"*) printf '{{"swagger":"2.0","info":{{"title":"Bazarr","version":"1.0"}}}}' ;;
esac
exit 0
"#,
        dir.join("calls.log").display(),
    );
    let docker = bin_dir.join("docker");
    fs::write(&docker, script).expect("fake docker script should be writable");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&docker, fs::Permissions::from_mode(0o755))
            .expect("fake docker should be markable executable");
    }
}

/// Run the compiled helper binary with the fake `docker` on `PATH`.
fn run_helper(dir: &Path, extra_args: &[&str]) -> std::process::Output {
    let bin_dir = dir.join("bin");
    let path = format!(
        "{}:{}",
        bin_dir.display(),
        std::env::var("PATH").expect("PATH should be set")
    );
    Command::new(env!("CARGO_BIN_EXE_bazarr-docs-helper"))
        .args(extra_args)
        .env("PATH", path)
        .env("BAZARR_DOCS_HELPER_MAX_ATTEMPTS", "2")
        .env("BAZARR_DOCS_HELPER_POLL_INTERVAL_MS", "1")
        .current_dir(dir)
        .output()
        .expect("the helper binary should run")
}

#[test]
fn main_downloads_api_docs_and_cleans_up() {
    let dir = std::env::temp_dir().join(format!("bazarr-docs-helper-test-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir should be creatable");
    install_fake_docker(&dir, true);

    let output_path = dir.join("out").join("bazarr-api.json");
    fs::create_dir_all(output_path.parent().expect("output should have a parent"))
        .expect("output dir should be creatable");
    let output = run_helper(
        &dir,
        &[
            "--output",
            output_path.to_str().expect("path should be UTF-8"),
        ],
    );

    assert!(
        output.status.success(),
        "the helper should exit 0, stderr: {}",
        String::from_utf8_lossy(&output.stderr),
    );

    let docs = fs::read_to_string(&output_path)
        .expect("main should have written the API docs to the output file");
    assert!(
        docs.contains("\"swagger\""),
        "the output should contain the swagger document, got: {docs}",
    );

    let calls =
        fs::read_to_string(dir.join("calls.log")).expect("the fake docker should have been called");
    assert!(
        calls.contains("run --detach"),
        "main should have started the container, calls:\n{calls}",
    );
    assert!(
        calls.contains("api/system/status"),
        "main should have polled the health endpoint, calls:\n{calls}",
    );
    // A hollowed-out `fetch_docs` (Ok(())) would skip the download entirely:
    // the output file assertion above could only pass if the docs were
    // fetched from a docs endpoint.
    assert!(
        calls.contains("/api/swagger.json")
            || calls.contains("/api/doc")
            || calls.contains("/swagger.json")
            || calls.contains("/api/openapi.json"),
        "main should have fetched the API docs from a docs endpoint, calls:\n{calls}",
    );
    assert!(
        calls.contains("rm --force bazarr-docs-helper"),
        "main should have removed the container, calls:\n{calls}",
    );

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn main_fails_when_the_container_never_becomes_healthy() {
    let dir = std::env::temp_dir().join(format!(
        "bazarr-docs-helper-unhealthy-{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("temp dir should be creatable");
    install_fake_docker(&dir, false);

    let output_path = dir.join("bazarr-api.json");
    let output = run_helper(
        &dir,
        &[
            "--output",
            output_path.to_str().expect("path should be UTF-8"),
        ],
    );

    assert!(
        !output.status.success(),
        "the helper should fail when Bazarr never becomes healthy",
    );
    assert!(
        !output_path.exists(),
        "no docs file should be written on failure",
    );

    // Cleanup still runs even though the download failed.
    let calls =
        fs::read_to_string(dir.join("calls.log")).expect("the fake docker should have been called");
    assert!(
        calls.contains("rm --force bazarr-docs-helper"),
        "main should remove the container even on failure, calls:\n{calls}",
    );

    fs::remove_dir_all(&dir).ok();
}

/// Health-check polarity: a health endpoint that answers with a non-200
/// status code must never be treated as healthy.
///
/// Kills the `out.trim() == "200"` → `!=` mutant, which inverts the check:
/// with that mutant a healthy service never becomes ready while a degraded
/// one (health 500, docs still served) sails through and exits 0.
#[test]
fn health_check_requires_an_actual_200_status() {
    let dir = std::env::temp_dir().join(format!(
        "bazarr-docs-helper-degraded-{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("temp dir should be creatable");
    // Health endpoint reports 500, but the swagger endpoint still works —
    // only the status comparison decides the outcome.
    install_fake_docker(&dir, false);

    let output_path = dir.join("bazarr-api.json");
    let output = run_helper(
        &dir,
        &[
            "--output",
            output_path.to_str().expect("path should be UTF-8"),
        ],
    );

    assert!(
        !output.status.success(),
        "a non-200 health status must not be treated as healthy",
    );
    assert!(
        !output_path.exists(),
        "no docs should be downloaded when the health check fails",
    );

    fs::remove_dir_all(&dir).ok();
}
