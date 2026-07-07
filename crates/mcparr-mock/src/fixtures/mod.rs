//! Deterministic, realistic mock data for each `API` family.
//!
//! Each family has its own submodule with `serde`-serialisable structs whose
//! field names and shapes mirror the upstream `JSON` payloads. The fixtures are
//! constructed via `const`-friendly `Default`-like functions so the server can
//! serve them without any runtime randomness.

pub mod qbittorrent;
pub mod sabnzbd;
pub mod servarr;
