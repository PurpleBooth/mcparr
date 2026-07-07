//! `serde` models for the `SABnzbd` queue `API`.

use serde::{Deserialize, Serialize};

/// Wrapper for the top-level `SABnzbd` response, which nests the queue under a
/// `queue` key.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QueueWrapper {
    /// The nested queue payload.
    pub queue: Queue,
}

/// Top-level queue payload from `GET /api?mode=queue&output=json`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Queue {
    /// Overall queue status (`Downloading`, `Paused`, …).
    pub status: String,
    /// Whether the queue is globally paused.
    pub paused: bool,
    /// Number of active download slots.
    pub noofslots: i32,
    /// Human-readable current speed string.
    pub speed: String,
    /// Individual download slots in the queue.
    pub slots: Vec<QueueSlot>,
}

/// A single entry within the `SABnzbd` queue.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QueueSlot {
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

#[cfg(test)]
mod tests {
    use super::{Queue, QueueSlot};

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
        let queue: Queue = serde_json::from_value(json.clone())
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
        let first: &QueueSlot = queue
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
        let reparsed: Queue = serde_json::from_value(json)
            .expect("the queue object should survive a second round-trip");
        assert_eq!(
            reparsed.slots.len(),
            queue.slots.len(),
            "a second deserialisation should yield the same slot count"
        );
    }
}
