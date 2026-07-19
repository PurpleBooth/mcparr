//! `qBittorrent` MCP server.
//!
//! `BitTorrent` client. Speaks the Model Context Protocol over stdio,
//! bridging a running `qBittorrent` instance's Web `API` to MCP tool calls.

use mcparr_bin::{AuthType, ServiceConfig, run_service};
use mcparr_tools::QbittorrentTools;

#[tokio::main]
async fn main() -> miette::Result<()> {
    run_service(
        ServiceConfig::new("qbittorrent", "qBittorrent", "QBITTORRENT")
            .description("BitTorrent client")
            .auth(AuthType::UsernamePassword),
        |args| QbittorrentTools::new(&args.url, &args.credential1, &args.credential2),
    )
    .await
}
