//! `Kapowarr` MCP server.
//!
//! Comic book library manager. Speaks the Model Context Protocol over stdio,
//! bridging a running `Kapowarr` instance's `REST` `API` to MCP tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::KapowarrTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("kapowarr", "Kapowarr", "KAPOWARR")
            .description("Comic book library manager"),
        |args| KapowarrTools::new(&args.url, &args.credential1),
    )
    .await
}
