//! `Mylar3` MCP server.
//!
//! Comic book manager. Speaks the Model Context Protocol over stdio, bridging
//! a running `Mylar3` instance's `REST` `API` to MCP tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::MylarTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("mylar", "Mylar3", "MYLAR").description("Comic book manager"),
        |args| MylarTools::new(&args.url, &args.credential1),
    )
    .await
}
