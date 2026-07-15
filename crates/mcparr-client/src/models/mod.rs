//! Data Transfer Objects (`DTO`s) deserialised from upstream `JSON` responses.
//!
//! Each `DTO` struct is a `serde` model that mirrors the wire format of the
//! upstream `API`. The `DTO` types are converted to and from the pure domain
//! types in [`mcparr_domain`] via `From` implementations, keeping the domain
//! layer free of serialisation concerns.

pub mod qbittorrent;
pub mod sabnzbd;
pub mod servarr;

pub use qbittorrent::TorrentDto;
pub use sabnzbd::{QueueDto, QueueSlotDto, QueueWrapperDto};
pub use servarr::{CommandStatusDto, SeriesDto, SystemStatusDto};
