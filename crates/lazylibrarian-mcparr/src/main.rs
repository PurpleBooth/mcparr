//! `LazyLibrarian` MCP server.
//!
//! Book manager. Speaks the Model Context Protocol over stdio, bridging a
//! running `LazyLibrarian` instance's `REST` `API` to MCP tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::LazyLibrarianTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("lazylibrarian", "LazyLibrarian", "LAZYLIBRARIAN")
            .description("Book manager"),
        |args| LazyLibrarianTools::new(&args.url, &args.credential1),
    )
    .await
}
