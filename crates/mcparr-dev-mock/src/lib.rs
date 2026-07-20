//! Dev-only in-process mock `HTTP` servers for the three media-service `API`
//! families consumed by `mcparr` integration tests.
//!
//! The crate exports a single [`MockServer`] which, when started via
//! [`MockServer::start`], binds a `TCP` listener on `127.0.0.1:0`, serves an
//! `axum` router covering the `Servarr`, `qBittorrent`, and `SABnzbd` `API`
//! families, and hands back its base `URL`. All three families are served from
//! the same listener and are distinguished by path prefix.
//!
//! The mock data is deterministic and realistic enough to exercise the real
//! shapes returned by each upstream service, without requiring a live
//! deployment of any of them. This crate is only ever a dev-dependency and
//! never links into the shipped service binaries.

mod bazarr;
mod error;
mod fixtures;
mod kapowarr;
mod lazylibrarian;
mod mylar;
mod nzbget;
mod oauth;
mod overseerr;
mod qbittorrent;
mod sabnzbd;
mod servarr;
mod server;
mod state;

pub use error::MockServerError;
pub use oauth::OAuthState;
pub use server::MockServer;
