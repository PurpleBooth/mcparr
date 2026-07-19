//! `SABnzbd` MCP server.
//!
//! Usenet downloader. Speaks the Model Context Protocol over stdio, bridging
//! a running `SABnzbd` instance's `REST` `API` to MCP tool calls.

use mcparr_bin::{ServiceConfig, run_service};
use mcparr_tools::SabnzbdTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("sabnzbd", "SABnzbd", "SABNZBD").description("Usenet downloader"),
        |args| SabnzbdTools::new(&args.url, &args.credential1),
    )
    .await
}
