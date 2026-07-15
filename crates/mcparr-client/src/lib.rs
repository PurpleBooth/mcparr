//! Typed async `HTTP` clients for the three media-service `API` families used by
//! the `mcparr` `MCP` servers.
//!
//! Each client wraps a [`reqwest::Client`] and exposes strongly-typed methods
//! for the handful of upstream endpoints the servers rely on. The typed
//! methods return pure domain types from [`mcparr_domain`]; the `serde` `DTO`
//! structs that handle `JSON` mapping live in the [`models`] module and are
//! an implementation detail of the transport layer.
//!
//! Failures are surfaced as [`ClientError`], a small enum that is also a
//! [`miette::Diagnostic`] so that operator-facing errors carry a suggested fix.
//!
//! When the upstream service sits behind an `OAuth2` auth proxy, an
//! [`OAuthConfig`] / [`TokenManager`] can be supplied to obtain and cache
//! bearer tokens automatically.

mod bazarr;
mod error;
mod http;
mod kapowarr;
mod lazylibrarian;
mod models;
mod mylar;
mod nzbget;
mod oauth;
mod overseerr;
mod qbittorrent;
mod sabnzbd;
mod servarr;
mod url_builder;

pub use bazarr::BazarrClient;
pub use error::ClientError;
pub use http::ensure_success;
pub use kapowarr::KapowarrClient;
pub use lazylibrarian::LazyLibrarianClient;
pub use mcparr_domain::{CommandStatus, Queue, QueueSlot, Series, SystemStatus, Torrent};
pub use models::{
    CommandStatusDto, QueueDto, QueueSlotDto, QueueWrapperDto, SeriesDto, SystemStatusDto,
    TorrentDto,
};
pub use mylar::MylarClient;
pub use nzbget::NzbgetClient;
pub use oauth::{OAuthConfig, OAuthError, TokenManager};
pub use overseerr::OverseerrClient;
pub use qbittorrent::QbittorrentClient;
pub use sabnzbd::SabnzbdClient;
pub use servarr::ServarrClient;
pub use url_builder::{UrlBuildError, build_query_url, build_url};
