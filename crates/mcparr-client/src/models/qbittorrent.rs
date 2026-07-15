//! `serde` `DTO` for the `qBittorrent` `Web API` torrent listing.
//!
//! This struct mirrors the `JSON` wire format and converts to and from the
//! pure domain type [`mcparr_domain::Torrent`].

use mcparr_domain::Torrent;
use serde::{Deserialize, Serialize};

/// `DTO` for a single torrent entry from `GET /api/v2/torrents/info`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct TorrentDto {
    /// Info-hash identifying the torrent.
    pub hash: String,
    /// Human-readable name of the torrent.
    pub name: String,
    /// Current `qBittorrent` state string (`downloading`, `uploading`, …).
    pub state: String,
    /// Unix timestamp at which the torrent was added.
    pub added_on: i64,
    /// Total size in bytes.
    pub size: i64,
    /// Download progress as a fraction in the range `0.0..=1.0`.
    pub progress: f64,
    /// Current download speed in bytes per second.
    pub dlspeed: i64,
    /// Current upload speed in bytes per second.
    pub upspeed: i64,
    /// Category label assigned in `qBittorrent`.
    pub category: String,
    /// Cumulative share ratio.
    pub ratio: f64,
}

impl From<TorrentDto> for Torrent {
    fn from(dto: TorrentDto) -> Self {
        Self {
            hash: dto.hash,
            name: dto.name,
            state: dto.state,
            added_on: dto.added_on,
            size: dto.size,
            progress: dto.progress,
            dlspeed: dto.dlspeed,
            upspeed: dto.upspeed,
            category: dto.category,
            ratio: dto.ratio,
        }
    }
}

impl From<Torrent> for TorrentDto {
    fn from(domain: Torrent) -> Self {
        Self {
            hash: domain.hash,
            name: domain.name,
            state: domain.state,
            added_on: domain.added_on,
            size: domain.size,
            progress: domain.progress,
            dlspeed: domain.dlspeed,
            upspeed: domain.upspeed,
            category: domain.category,
            ratio: domain.ratio,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TorrentDto;

    #[test]
    fn deserialises_a_torrent() {
        let json = r#"{
            "hash": "abcdef0123456789abcdef0123456789abcdef01",
            "name": "Ubuntu 24.04 LTS",
            "state": "downloading",
            "added_on": 1700000000,
            "size": 4844443648,
            "progress": 0.42,
            "dlspeed": 1048576,
            "upspeed": 131072,
            "category": "iso",
            "ratio": 0.1
        }"#;
        let torrent: TorrentDto = serde_json::from_str(json)
            .expect("a torrents/info entry should round-trip through serde");
        assert_eq!(
            torrent.hash, "abcdef0123456789abcdef0123456789abcdef01",
            "hash should map from the JSON string"
        );
        assert_eq!(
            torrent.state, "downloading",
            "state should map from the JSON string"
        );
        assert_eq!(
            torrent.added_on, 1_700_000_000,
            "added_on should deserialise as a Unix timestamp"
        );
        assert!(
            (torrent.progress - 0.42).abs() < f64::EPSILON,
            "progress should round-trip as the floating-point value 0.42"
        );
        assert_eq!(
            torrent.category, "iso",
            "category should map from the JSON string"
        );
    }

    #[test]
    fn torrent_dto_round_trips_through_domain() {
        let dto = TorrentDto {
            hash: "abc".into(),
            name: "test".into(),
            state: "downloading".into(),
            added_on: 1_700_000_000,
            size: 1_000_000,
            progress: 0.5,
            dlspeed: 100,
            upspeed: 50,
            category: "tv".into(),
            ratio: 1.0,
        };
        let domain: mcparr_domain::Torrent = dto.clone().into();
        let back: TorrentDto = domain.into();
        assert_eq!(dto, back, "DTO should round-trip through the domain type");
    }
}
