//! Standalone wrapper around [`mcparr_dev_mock::MockServer`] so specdown
//! acceptance tests can spin up a deterministic mock upstream as a
//! `background` process on a known port.
//!
//! `mcparr-dev-mock-server --port <P> --api-key <K>` binds `127.0.0.1:P` and
//! serves every `API` family (`Servarr`, `Bazarr`, …, `SABnzbd`) until killed.

use std::process::ExitCode;

use clap::Parser;
use mcparr_dev_mock::MockServer;

/// Launch the mcparr mock `HTTP` server.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// `TCP` port to bind on `127.0.0.1`. `0` lets the `OS` pick one.
    #[arg(long, default_value_t = 0)]
    port: u16,
    /// `API` key accepted by every mock family.
    #[arg(long, default_value = "test-key")]
    api_key: String,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match MockServer::start_on_port(&cli.api_key, cli.port).await {
        Ok(server) => {
            eprintln!("mock-server listening on {}", server.base_url());
            // Run until the process is killed by the test harness.
            std::future::pending::<()>().await;
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_defaults_port_to_zero_and_key_to_test_key() {
        let cli = Cli::try_parse_from(["mcparr-dev-mock-server"]).expect("default args parse");
        assert_eq!(
            cli.port, 0,
            "port should default to 0 so the OS picks an ephemeral port"
        );
        assert_eq!(
            cli.api_key, "test-key",
            "api key should default to test-key to match the task docs"
        );
    }

    #[test]
    fn cli_accepts_explicit_port_and_key() {
        let cli = Cli::try_parse_from([
            "mcparr-dev-mock-server",
            "--port",
            "19400",
            "--api-key",
            "k",
        ])
        .expect("explicit args parse");
        assert_eq!(
            cli.port, 19400,
            "the --port flag should override the default"
        );
        assert_eq!(
            cli.api_key, "k",
            "the --api-key flag should override the default"
        );
    }
}
