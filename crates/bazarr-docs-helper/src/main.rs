//! Helper binary that spins up a `Bazarr` container in `Docker`, downloads its
//! `API` documentation, then tears the container down.
//!
//! Usage:
//! ```text
//! cargo run -p bazarr-docs-helper -- [--output <path>] [--image <image>] [--port <port>]
//! ```
//!
//! By default the `Swagger` `JSON` is written to `./bazarr-api.json`.

use std::path::PathBuf;
use std::time::Duration;

use tokio::process::Command;

/// Default `Docker` image for `Bazarr`.
const DEFAULT_IMAGE: &str = "ghcr.io/morpheus65535/bazarr:latest";

/// Default host port to map the container's `6767` port to.
const DEFAULT_PORT: &str = "6767";

/// How long to wait between health-check polls.
const POLL_INTERVAL: Duration = Duration::from_secs(3);

/// Poll interval between health checks. Overridable via
/// `BAZARR_DOCS_HELPER_POLL_INTERVAL_MS` so tests stay fast.
fn poll_interval() -> Duration {
    std::env::var("BAZARR_DOCS_HELPER_POLL_INTERVAL_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .map_or(POLL_INTERVAL, Duration::from_millis)
}

/// Maximum number of health-check attempts before giving up.
const MAX_ATTEMPTS: usize = 40;

/// Maximum number of health-check attempts before giving up. Overridable via
/// `BAZARR_DOCS_HELPER_MAX_ATTEMPTS` so failure-path tests stay fast.
fn max_attempts() -> usize {
    std::env::var("BAZARR_DOCS_HELPER_MAX_ATTEMPTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(MAX_ATTEMPTS)
}

/// Default output path for the downloaded `API` docs.
const DEFAULT_OUTPUT: &str = "bazarr-api.json";

/// Entry point.
#[tokio::main]
async fn main() -> miette::Result<()> {
    let output = arg_value("--output", DEFAULT_OUTPUT);
    let image = arg_value("--image", DEFAULT_IMAGE);
    let port = arg_value("--port", DEFAULT_PORT);

    let container_name = "bazarr-docs-helper";

    println!("Starting Bazarr container ({image}) on port {port} …");
    run_docker([
        "run",
        "--detach",
        "--rm",
        "--name",
        container_name,
        "-p",
        &format!("{port}:6767"),
        "-e",
        "BAZARR_API_KEY=docs-helper",
        &image,
    ])
    .await?;

    // Ensure cleanup runs even if doc download fails.
    let result = fetch_docs(container_name, &port, &output).await;

    println!("Removing container …");
    let _ = run_docker(["rm", "--force", container_name]).await;

    result
}

/// Download the `API` documentation from the running container.
async fn fetch_docs(container_name: &str, port: &str, output: &str) -> miette::Result<()> {
    println!("Waiting for Bazarr to become healthy …");
    let base = format!("http://localhost:{port}");

    let mut healthy = false;
    let attempts = max_attempts();
    for attempt in 1..=attempts {
        let status = run_docker([
            "exec",
            container_name,
            "curl",
            "--silent",
            "--output",
            "/dev/null",
            "--write-out",
            "%{http_code}",
            "http://localhost:6767/api/system/status",
        ])
        .await;

        if let Ok(out) = status {
            if out.trim() == "200" {
                healthy = true;
                break;
            }
        }

        if attempt % 5 == 0 {
            println!("  …still waiting (attempt {attempt}/{attempts})");
        }
        tokio::time::sleep(poll_interval()).await;
    }

    if !healthy {
        return Err(miette::miette!(
            "Bazarr did not become healthy within {attempts} attempts"
        ));
    }

    println!("Bazarr is healthy. Downloading API docs …");

    // Try common Swagger / OpenAPI endpoints.
    let candidates = [
        "/api/swagger.json",
        "/api/doc",
        "/swagger.json",
        "/api/openapi.json",
    ];

    for path in &candidates {
        let url = format!("{base}{path}");
        let result = run_docker(["exec", container_name, "curl", "--silent", "--fail", &url]).await;

        if let Ok(body) = result {
            if !body.is_empty() && (body.contains("\"swagger\"") || body.contains("\"openapi\"")) {
                let out_path = PathBuf::from(output);
                std::fs::write(&out_path, &body)
                    .map_err(|e| miette::miette!("failed to write {output}: {e}"))?;
                println!(
                    "Downloaded API docs ({url}) → {output} ({} bytes)",
                    body.len()
                );
                return Ok(());
            }
        }
    }

    Err(miette::miette!(
        "Could not find API docs at any known endpoint. \
         Tried: {}",
        candidates
            .iter()
            .map(|p| format!("{base}{p}"))
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

/// Run a `Docker` command and return its stdout on success.
async fn run_docker<I, S>(args: I) -> miette::Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let output = Command::new("docker")
        .args(args)
        .output()
        .await
        .map_err(|e| miette::miette!("failed to run docker: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(miette::miette!("docker command failed: {stderr}"));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Extract `--flag value` from the program arguments, falling back to `default`.
fn arg_value(flag: &str, default: &str) -> String {
    let args: Vec<String> = std::env::args().collect();
    for (i, arg) in args.iter().enumerate() {
        if arg == flag {
            if let Some(value) = args.get(i + 1) {
                return value.clone();
            }
        }
    }
    default.to_string()
}
