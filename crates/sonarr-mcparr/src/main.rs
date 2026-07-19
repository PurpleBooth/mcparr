//! Sonarr MCP server.
//!
//! TV series manager. Speaks the Model Context Protocol over stdio, bridging
//! a running `Sonarr` instance's `REST` `API` to MCP tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::ServarrTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("sonarr", "Sonarr", "SONARR").description("TV series manager"),
        |args| ServarrTools::new(&args.url, &args.credential1),
    )
    .await
}
