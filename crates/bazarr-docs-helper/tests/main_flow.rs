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
    run_helper_with_env(dir, extra_args, &[])
}

/// Run the helper with extra environment variable overrides, in addition to
/// the defaults that keep the test fast (`MAX_ATTEMPTS=2`, `POLL_INTERVAL=1ms`).
fn run_helper_with_env(
    dir: &Path,
    extra_args: &[&str],
    extra_env: &[(&str, &str)],
) -> std::process::Output {
    let bin_dir = dir.join("bin");
    let path = format!(
        "{}:{}",
        bin_dir.display(),
        std::env::var("PATH").expect("PATH should be set")
    );
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_bazarr-docs-helper"));
    cmd.args(extra_args)
        .env("PATH", path)
        .env("BAZARR_DOCS_HELPER_MAX_ATTEMPTS", "2")
        .env("BAZARR_DOCS_HELPER_POLL_INTERVAL_MS", "1")
        .current_dir(dir);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    cmd.output().expect("the helper binary should run")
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

/// The "still waiting" progress message must fire on the every-5th attempt
/// boundary (attempt 5, 10, …), and only there.
///
/// This kills three mutants on `if attempt % 5 == 0` at once:
/// - `%` → `/` (division: attempt 5 → 5/5==0 false, never prints)
/// - `%` → `+` (addition: attempt 5 → 5+5==0 false, never prints)
/// - `==` → `!=` (inverted: prints on attempts 1-4, 6-9 instead of 5, 10)
///
/// With five unhealthy attempts the real code prints the progress message
/// exactly once (at attempt 5); each mutant above changes that count.
#[test]
fn progress_message_is_printed_on_every_fifth_attempt() {
    let dir = std::env::temp_dir().join(format!(
        "bazarr-docs-helper-progress-{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("temp dir should be creatable");
    // The container never reports 200, so all five attempts run.
    install_fake_docker(&dir, false);

    let output = run_helper_with_env(
        &dir,
        &[
            "--output",
            dir.join("bazarr-api.json")
                .to_str()
                .expect("path should be UTF-8"),
        ],
        &[("BAZARR_DOCS_HELPER_MAX_ATTEMPTS", "5")],
    );

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = format!("{stdout}{stderr}");

    // The real code prints "still waiting (attempt 5/5)" exactly once.
    // The `==` → `!=` mutant prints attempts 1,2,3,4 but NOT 5.
    // The `%` → `/` and `%` → `+` mutants never print at all.
    let progress_count = combined.matches("still waiting").count();
    assert_eq!(
        progress_count, 1,
        "the progress message should fire once (at attempt 5 of 5), got {progress_count} occurrences in:\n{combined}",
    );

    fs::remove_dir_all(&dir).ok();
}

/// A response body that is non-empty but contains neither `"swagger"` nor
/// `"openapi"` must be rejected — the helper must not write arbitrary
/// non-doc content to the output file.
///
/// Kills the `&&` → `||` mutant on
/// `!body.is_empty() && (body.contains("swagger") || …)`, which would accept
/// any non-empty body and write it as if it were the API docs.
#[test]
fn non_empty_body_without_swagger_markers_is_rejected() {
    let dir =
        std::env::temp_dir().join(format!("bazarr-docs-helper-nonspec-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir should be creatable");

    // Build a fake docker whose docs endpoint serves a non-empty body that
    // contains neither swagger nor openapi markers.
    let bin_dir = dir.join("bin");
    fs::create_dir_all(&bin_dir).expect("fake bin dir should be creatable");
    let script = format!(
        r#"#!/bin/sh
log="{}"
echo "$*" >> "$log"
case "$*" in
  *"api/system/status"*) printf '200' ;;
  *"/api/swagger.json"*) printf '<html>not a swagger doc</html>' ;;
  *"/api/doc"*) printf '<html>not an openapi doc</html>' ;;
  *"/swagger.json"*) printf '<html>still not docs</html>' ;;
  *"/api/openapi.json"*) printf '<html>definitely not docs</html>' ;;
esac
exit 0
"#,
        dir.join("calls.log").display(),
    );
    let docker = bin_dir.join("docker");
    fs::write(&docker, script).expect("fake docker script should be writable");
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&docker, fs::Permissions::from_mode(0o755))
            .expect("fake docker should be markable executable");
    }

    let output_path = dir.join("bazarr-api.json");
    let output = run_helper(
        &dir,
        &[
            "--output",
            output_path.to_str().expect("path should be UTF-8"),
        ],
    );

    // The real code rejects the body and fails; the `&&`→`||` mutant would
    // accept the first non-empty body and exit 0.
    assert!(
        !output.status.success(),
        "a non-empty body without swagger/openapi markers must be rejected, not written as docs; stderr: {}",
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        !output_path.exists(),
        "no docs file should be written when no endpoint serves a swagger/openapi document",
    );

    fs::remove_dir_all(&dir).ok();
}
