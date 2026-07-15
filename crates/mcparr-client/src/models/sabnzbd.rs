//! `serde` `DTO`s for the `SABnzbd` queue `API`.
//!
//! These structs mirror the `JSON` wire format and convert to and from the
//! pure domain types in [`mcparr_domain`].

use mcparr_domain::{Queue, QueueSlot};
use serde::{Deserialize, Serialize};

/// `DTO` wrapper for the top-level `SABnzbd` response, which nests the queue
/// under a `queue` key.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct QueueWrapperDto {
    /// The nested queue payload.
    pub queue: QueueDto,
}

/// `DTO` for the top-level queue payload from
/// `GET /api?mode=queue&output=json`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct QueueDto {
    /// Overall queue status (`Downloading`, `Paused`, …).
    pub status: String,
    /// Whether the queue is globally paused.
    pub paused: bool,
    /// Number of active download slots.
    pub noofslots: i32,
    /// Human-readable current speed string.
    pub speed: String,
    /// Individual download slots in the queue.
    pub slots: Vec<QueueSlotDto>,
}

/// `DTO` for a single entry within the `SABnzbd` queue.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct QueueSlotDto {
    /// `SABnzbd` internal `nzo` identifier.
    pub nzo_id: String,
    /// Display name of the queued `NZB`.
    pub filename: String,
    /// Slot status string (`Queued`, `Downloading`, …).
    pub status: String,
    /// Total size as a human-readable string.
    pub size: String,
    /// Remaining size as a human-readable string.
    pub sizeleft: String,
    /// Completion percentage as a string.
    pub percentage: String,
}

impl From<QueueDto> for Queue {
    fn from(dto: QueueDto) -> Self {
        Self {
            status: dto.status,
            paused: dto.paused,
            noofslots: dto.noofslots,
            speed: dto.speed,
            slots: dto.slots.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<Queue> for QueueDto {
    fn from(domain: Queue) -> Self {
        Self {
            status: domain.status,
            paused: domain.paused,
            noofslots: domain.noofslots,
            speed: domain.speed,
            slots: domain.slots.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<QueueSlotDto> for QueueSlot {
    fn from(dto: QueueSlotDto) -> Self {
        Self {
            nzo_id: dto.nzo_id,
            filename: dto.filename,
            status: dto.status,
            size: dto.size,
            sizeleft: dto.sizeleft,
            percentage: dto.percentage,
        }
    }
}

impl From<QueueSlot> for QueueSlotDto {
    fn from(domain: QueueSlot) -> Self {
        Self {
            nzo_id: domain.nzo_id,
            filename: domain.filename,
            status: domain.status,
            size: domain.size,
            sizeleft: domain.sizeleft,
            percentage: domain.percentage,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{QueueDto, QueueSlotDto};

    #[test]
    fn deserialises_a_queue_with_slots() {
        let json = serde_json::json!({
            "status": "Downloading",
            "paused": false,
            "noofslots": 2,
            "speed": "2.4 MB/s",
            "slots": [
                {
                    "nzo_id": "SABnzbd_nzo_abc123",
                    "filename": "Ubuntu 24.04.nzb",
                    "status": "Downloading",
                    "size": "4.5 GB",
                    "sizeleft": "2.1 GB",
                    "percentage": "53"
                },
                {
                    "nzo_id": "SABnzbd_nzo_def456",
                    "filename": "Debian 12.nzb",
                    "status": "Queued",
                    "size": "3.8 GB",
                    "sizeleft": "3.8 GB",
                    "percentage": "0"
                }
            ]
        });
        let queue: QueueDto = serde_json::from_value(json.clone())
            .expect("a queue object with slots should round-trip through serde");
        assert_eq!(
            queue.status, "Downloading",
            "status should map from the JSON string"
        );
        assert!(
            !queue.paused,
            "paused should be false when the JSON value is false"
        );
        assert_eq!(
            queue.noofslots, 2,
            "noofslots should deserialise into noofslots"
        );
        assert_eq!(
            queue.speed, "2.4 MB/s",
            "speed should map from the JSON string"
        );
        assert_eq!(
            queue.slots.len(),
            2,
            "two slot objects should deserialise into two entries"
        );
        let first: &QueueSlotDto = queue
            .slots
            .first()
            .expect("the queue should contain at least one slot");
        assert_eq!(
            first.nzo_id, "SABnzbd_nzo_abc123",
            "nzo_id should map from the JSON string"
        );
        assert_eq!(
            first.percentage, "53",
            "percentage should remain a string as emitted by SABnzbd"
        );
        let reparsed: QueueDto = serde_json::from_value(json)
            .expect("the queue object should survive a second round-trip");
        assert_eq!(
            reparsed.slots.len(),
            queue.slots.len(),
            "a second deserialisation should yield the same slot count"
        );
    }

    #[test]
    fn queue_dto_round_trips_through_domain() {
        let dto = QueueDto {
            status: "Downloading".into(),
            paused: false,
            noofslots: 1,
            speed: "1 MB/s".into(),
            slots: vec![QueueSlotDto {
                nzo_id: "abc".into(),
                filename: "test.nzb".into(),
                status: "Downloading".into(),
                size: "1 GB".into(),
                sizeleft: "500 MB".into(),
                percentage: "50".into(),
            }],
        };
        let domain: mcparr_domain::Queue = dto.clone().into();
        let back: QueueDto = domain.into();
        assert_eq!(dto, back, "DTO should round-trip through the domain type");
    }

    #[test]
    fn queue_slot_dto_round_trips_through_domain() {
        let dto = QueueSlotDto {
            nzo_id: "abc".into(),
            filename: "test.nzb".into(),
            status: "Downloading".into(),
            size: "1 GB".into(),
            sizeleft: "500 MB".into(),
            percentage: "50".into(),
        };
        let domain: mcparr_domain::QueueSlot = dto.clone().into();
        let back: QueueSlotDto = domain.into();
        assert_eq!(dto, back, "DTO should round-trip through the domain type");
    }
}
