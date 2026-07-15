//! Pure domain models for the `mcparr` media-server toolkit.
//!
//! This crate contains the domain types that represent the core business
//! concepts of the media-service APIs — series, command status, system status,
//! download queues, and torrents. The types are deliberately free of
//! serialisation (`serde`), networking (`reqwest`), and framework dependencies
//! so that domain logic can be tested and reasoned about in isolation.
//!
//! Infrastructure crates (`mcparr-client`) provide `DTO` (Data Transfer
//! Object) wrappers that handle `JSON` serialisation and conversion to and
//! from these domain types.

mod error;
mod models;

pub use error::DomainError;
pub use models::{CommandStatus, Queue, QueueSlot, Series, SystemStatus, Torrent};
