//! Whisparr MCP server.
//!
//! Adult content manager (Servarr family). Speaks the Model Context Protocol
//! over stdio, bridging a running `Whisparr` instance's `REST` `API` to MCP
//! tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::ServarrTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("whisparr", "Whisparr", "WHISPARR").description("Adult content manager"),
        |args| ServarrTools::new(&args.url, &args.credential1),
    )
    .await
}
