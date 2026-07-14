//! Radarr MCP server.
//!
//! Film manager. Speaks the Model Context Protocol over stdio, bridging a
//! running `Radarr` instance's `REST` `API` to MCP tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::ServarrTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("radarr", "Radarr", "RADARR").description("Film manager"),
        |args| ServarrTools::new(&args.url, &args.credential1),
    )
    .await
}
