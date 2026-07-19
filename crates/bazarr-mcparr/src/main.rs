//! `Bazarr` MCP server.
//!
//! Subtitle manager that companions `Sonarr` and `Radarr`. Speaks the Model
//! Context Protocol over stdio, bridging a running `Bazarr` instance's `REST`
//! `API` to MCP tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::BazarrTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("bazarr", "Bazarr", "BAZARR").description("Subtitle manager"),
        |args| BazarrTools::new(&args.url, &args.credential1),
    )
    .await
}
