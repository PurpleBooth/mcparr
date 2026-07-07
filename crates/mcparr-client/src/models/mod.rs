//! Plain-data structures deserialised from upstream `JSON` responses.
//!
//! Every struct is a pure `serde` model with no attached behaviour, keeping
//! the client methods in their own modules and the response shapes easy to
//! inspect and test in isolation.

mod qbittorrent;
mod sabnzbd;
mod servarr;

pub use qbittorrent::Torrent;
pub use sabnzbd::{Queue, QueueSlot, QueueWrapper};
pub use servarr::{CommandStatus, Series, SystemStatus};
