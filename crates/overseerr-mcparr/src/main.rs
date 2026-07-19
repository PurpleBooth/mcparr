//! Overseerr / Seerr MCP server.
//!
//! Media request manager. Speaks the Model Context Protocol over stdio,
//! bridging a running `Overseerr` or `Seerr` instance's `REST` `API` to MCP
//! tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::OverseerrTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("overseerr", "Overseerr", "OVERSEERR")
            .description("Media request manager"),
        |args| OverseerrTools::new(&args.url, &args.credential1),
    )
    .await
}
