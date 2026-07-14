//! `NZBGet` MCP server.
//!
//! Usenet downloader with a `JSON-RPC` API. Speaks the Model Context Protocol
//! over stdio, bridging a running `NZBGet` instance's `JSON-RPC` API to MCP
//! tool calls.

use mcparr_bin::{AuthType, ServiceConfig, run_service};
use mcparr_tools::NzbgetTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("nzbget", "NZBGet", "NZBGET")
            .description("Usenet downloader")
            .auth(AuthType::UsernamePassword),
        |args| NzbgetTools::new(&args.url, &args.credential1, &args.credential2),
    )
    .await
}
