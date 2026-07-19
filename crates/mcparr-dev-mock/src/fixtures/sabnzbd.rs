//! `SABnzbd` `API` fixture structs.
//!
//! These mirror the shape returned by `GET /api?mode=queue&output=json`.
//!
//! Newer endpoints return raw [`serde_json::Value`] fixtures so the consuming
//! `LLM` receives the full upstream payload without a lossy typed model.

use serde::Serialize;
use serde_json::json;

/// A single download slot within the `SABnzbd` queue.
#[derive(Debug, Serialize)]
pub struct QueueSlot {
    /// Internal `SABnzbd` job identifier.
    pub nzo_id: String,
    /// Human-readable file name.
    pub filename: String,
    /// Slot status, e.g. `Downloading`.
    pub status: String,
    /// Human-readable total size.
    pub size: String,
    /// Human-readable remaining size.
    pub sizeleft: String,
    /// Completion percentage as a string.
    pub percentage: String,
    /// Total size in megabytes.
    pub mb: String,
    /// Remaining size in megabytes.
    pub mb_remaining: String,
}

/// The `queue` object nested under the top-level `SABnzbd` response.
#[derive(Debug, Serialize)]
pub struct Queue {
    /// Overall queue status, e.g. `Idle`.
    pub status: String,
    /// Whether the queue is paused.
    pub paused: bool,
    /// Active download slots.
    pub slots: Vec<QueueSlot>,
    /// Total number of slots in the queue.
    pub noofslots: u32,
    /// Current download speed.
    pub speed: String,
}

/// Top-level `SABnzbd` queue response wrapper.
#[derive(Debug, Serialize)]
pub struct QueueResponse {
    /// The nested queue object.
    pub queue: Queue,
}

/// Top-level `SABnzbd` error response wrapper.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// Human-readable error message.
    pub error: String,
}

/// Construct the default queue-response fixture.
#[must_use]
pub fn queue_fixture() -> QueueResponse {
    QueueResponse {
        queue: Queue {
            status: "Idle".to_string(),
            paused: false,
            slots: vec![QueueSlot {
                nzo_id: "SABnzbd_nzo_abc123".to_string(),
                filename: "test.zip".to_string(),
                status: "Downloading".to_string(),
                size: "1.0 GB".to_string(),
                sizeleft: "500 MB".to_string(),
                percentage: "50".to_string(),
                mb: "1000.00".to_string(),
                mb_remaining: "500.00".to_string(),
            }],
            noofslots: 1,
            speed: "0.0".to_string(),
        },
    }
}

/// Response body for a successful `mode=addurl` call, containing the assigned
/// `nzo_id`.
#[derive(Debug, Serialize)]
pub struct AddUrlResponse {
    /// The `nzo_id` assigned to the newly added job.
    pub nzo_ids: Vec<String>,
}

/// Construct the `addurl` success-response fixture.
#[must_use]
pub fn add_url_fixture() -> AddUrlResponse {
    AddUrlResponse {
        nzo_ids: vec!["SABnzbd_nzo_newjob".to_string()],
    }
}

/// Response body for a successful `mode=queue` pause/resume call.
#[derive(Debug, Serialize)]
pub struct QueueActionResponse {
    /// Whether the queue is now paused.
    pub paused: bool,
}

/// Construct the pause-response fixture.
#[must_use]
pub fn pause_fixture() -> QueueActionResponse {
    QueueActionResponse { paused: true }
}

/// Construct the resume-response fixture.
#[must_use]
pub fn resume_fixture() -> QueueActionResponse {
    QueueActionResponse { paused: false }
}

/// Construct the download-history fixture as raw `JSON`.
#[must_use]
pub fn history_fixture() -> serde_json::Value {
    json!({
        "history": {
            "slots": [
                {
                    "nzo_id": "SABnzbd_nzo_hist1",
                    "name": "completed-download.zip",
                    "status": "Completed",
                    "size": "1.0 GB",
                    "bytes": 1_073_741_824_u64,
                    "path": "/downloads/completed/completed-download"
                }
            ],
            "noofslots": 1
        }
    })
}

/// Construct the server-statistics fixture as raw `JSON`.
#[must_use]
pub fn server_stats_fixture() -> serde_json::Value {
    json!({
        "total": 10_737_418_240_u64,
        "month": 5_368_709_120_u64,
        "week": 2_684_354_560_u64,
        "day": 1_342_177_280_u64,
        "servers": [
            {
                "servername": "main",
                "total": 10_737_418_240_u64,
                "month": 5_368_709_120_u64,
                "week": 2_684_354_560_u64,
                "day": 1_342_177_280_u64
            }
        ]
    })
}

/// Construct the full-status fixture as raw `JSON`.
#[must_use]
pub fn full_status_fixture() -> serde_json::Value {
    json!({
        "status": {
            "speed": "2.4 MB/s",
            "speed_abs": 2.4_f64,
            "queued": true,
            "paused": false,
            "noofslots": 1,
            "diskspace1": 100.0_f64,
            "diskspace2": 200.0_f64,
            "timeleft": "0:05:00"
        }
    })
}

/// Construct the version fixture as raw `JSON`.
#[must_use]
pub fn version_fixture() -> serde_json::Value {
    json!({
        "version": "4.2.3"
    })
}

/// Construct the configuration fixture as raw `JSON`.
#[must_use]
pub fn config_fixture() -> serde_json::Value {
    json!({
        "config": {
            "misc": {
                "speedlimit": "100",
                "complete_dir": "/downloads/complete",
                "download_dir": "/downloads/incomplete"
            }
        }
    })
}

/// Construct the delete-job fixture as raw `JSON`.
#[must_use]
pub fn delete_job_fixture() -> serde_json::Value {
    json!({
        "status": true,
        "nzo_ids": ["SABnzbd_nzo_abc123"]
    })
}

/// Construct the retry-job fixture as raw `JSON`.
#[must_use]
pub fn retry_job_fixture() -> serde_json::Value {
    json!({
        "status": true,
        "nzo_id": "SABnzbd_nzo_abc123"
    })
}

/// Construct the speed-limit fixture as raw `JSON`.
#[must_use]
pub fn speed_limit_fixture() -> serde_json::Value {
    json!({
        "status": true,
        "config": {
            "speedlimit": "50"
        }
    })
}

/// Construct the single-job pause fixture as raw `JSON`.
#[must_use]
pub fn toggle_pause_fixture() -> serde_json::Value {
    json!({
        "status": true,
        "nzo_id": "SABnzbd_nzo_abc123"
    })
}

/// Construct the change-complete-action fixture as raw `JSON`.
#[must_use]
pub fn change_complete_action_fixture() -> serde_json::Value {
    json!({
        "status": true,
        "action": "0"
    })
}

/// Construct the purge-queue fixture as raw `JSON`.
#[must_use]
pub fn purge_queue_fixture() -> serde_json::Value {
    json!({
        "status": true,
        "nzo_ids": []
    })
}

/// Construct the restart-repair fixture as raw `JSON`.
#[must_use]
pub fn restart_repair_fixture() -> serde_json::Value {
    json!({
        "status": true
    })
}

/// Construct the shutdown-restart fixture as raw `JSON`.
#[must_use]
pub fn shutdown_restart_fixture() -> serde_json::Value {
    json!({
        "status": true
    })
}

/// The error message returned when the `apikey` query parameter is wrong.
pub const API_KEY_INCORRECT: &str = "API Key Incorrect";
