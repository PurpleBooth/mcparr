//! Pure domain models representing the core business concepts of the
//! media-service APIs consumed by `mcparr`.
//!
//! Each type is a plain Rust struct or enum with no serialisation derives,
//! no networking types, and no framework coupling. Infrastructure crates
//! provide `DTO` wrappers that handle `JSON` mapping to and from these
//! types.

use crate::error::DomainError;

// ---------------------------------------------------------------------------
// Servarr family: Series, CommandStatus, SystemStatus
// ---------------------------------------------------------------------------

/// A series entry from the `Servarr` family (`Sonarr`, `Radarr`, `Lidarr`,
/// `Prowlarr`).
///
/// This is the domain representation of a series as returned by
/// `GET /api/v3/series`. It contains no serialisation attributes — the
/// infrastructure layer maps between this type and the wire `JSON` format.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    /// Numeric identifier assigned by the upstream `API`.
    pub id: i64,
    /// Display title of the series.
    pub title: String,
    /// Title normalised for alphabetical sorting.
    pub sort_title: String,
    /// Lifecycle status reported by the upstream (`continuing`, `ended`, …).
    pub status: String,
    /// Whether the series is marked as monitored in the upstream.
    pub monitored: bool,
    /// Release year of the first episode, when known.
    pub year: Option<i32>,
    /// `TheTVDB.com` identifier, when known.
    pub tvdb_id: Option<i32>,
    /// `IMDb` identifier, when known.
    pub imdb_id: Option<String>,
    /// Free-form synopsis text, when provided.
    pub overview: Option<String>,
    /// Genre tags attached to the series.
    pub genres: Vec<String>,
    /// On-disk library path, when the series has been imported.
    pub path: Option<String>,
    /// Identifier of the assigned quality profile, when set.
    pub quality_profile_id: Option<i32>,
}

impl Series {
    /// Returns `true` if the series has a continuation status.
    ///
    /// # Examples
    ///
    /// ```
    /// use mcparr_domain::Series;
    ///
    /// let s = Series {
    ///     id: 1, title: "A".into(), sort_title: "a".into(),
    ///     status: "continuing".into(), monitored: true,
    ///     year: None, tvdb_id: None, imdb_id: None,
    ///     overview: None, genres: vec![], path: None,
    ///     quality_profile_id: None,
    /// };
    /// assert!(s.is_continuing());
    /// ```
    #[must_use]
    pub fn is_continuing(&self) -> bool {
        self.status.eq_ignore_ascii_case("continuing")
    }

    /// Returns `true` if the series is monitored and has a `TVDB` identifier.
    #[must_use]
    pub fn is_tracked(&self) -> bool {
        self.monitored && self.tvdb_id.is_some()
    }
}

/// Command status payload from `POST /api/v3/command` on a `Servarr` upstream.
///
/// When a command (e.g. `RefreshSeries`) is posted, the upstream returns the
/// command's identifier, name, and current execution status.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandStatus {
    /// Identifier assigned by the upstream to this command invocation.
    pub id: i64,
    /// Command name, e.g. `RefreshSeries`.
    pub name: String,
    /// Execution status reported by the upstream (`queued`, `started`, …).
    pub status: String,
}

impl CommandStatus {
    /// Returns `true` when the command has completed (success or failure).
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.status.eq_ignore_ascii_case("completed")
            || self.status.eq_ignore_ascii_case("failed")
            || self.status.eq_ignore_ascii_case("aborted")
    }

    /// Returns `true` when the command is still queued or running.
    #[must_use]
    pub fn is_pending(&self) -> bool {
        self.status.eq_ignore_ascii_case("queued")
            || self.status.eq_ignore_ascii_case("started")
            || self.status.eq_ignore_ascii_case("running")
    }
}

/// `System` status payload from `GET /api/v3/system/status` on a `Servarr`
/// upstream.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemStatus {
    /// Upstream software version string.
    pub version: String,
    /// Human-readable application name (`appName` in the upstream `JSON`).
    pub app_name: String,
    /// Filesystem path to the application data directory (`appData`).
    pub app_data: Option<String>,
    /// Whether the upstream reports itself as running on `Windows` (`isWindows`).
    pub is_windows: bool,
}

// ---------------------------------------------------------------------------
// SABnzbd family: Queue, QueueSlot
// ---------------------------------------------------------------------------

/// Top-level queue payload from `GET /api?mode=queue&output=json` on `SABnzbd`.
#[derive(Debug, Clone, PartialEq)]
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

impl Queue {
    /// Returns `true` if the queue is currently paused.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.paused || self.status.eq_ignore_ascii_case("paused")
    }

    /// Returns the number of slots that are actively downloading.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.status.eq_ignore_ascii_case("downloading"))
            .count()
    }
}

/// A single entry within the `SABnzbd` queue.
#[derive(Debug, Clone, PartialEq)]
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

impl QueueSlot {
    /// Returns `true` if the slot is currently downloading.
    #[must_use]
    pub fn is_downloading(&self) -> bool {
        self.status.eq_ignore_ascii_case("downloading")
    }

    /// Returns the completion percentage as a parsed `f64`, or `None` if the
    /// string is not a valid number.
    #[must_use]
    pub fn percentage_value(&self) -> Option<f64> {
        self.percentage.parse::<f64>().ok()
    }
}

// ---------------------------------------------------------------------------
// qBittorrent family: Torrent
// ---------------------------------------------------------------------------

/// A single torrent entry from `GET /api/v2/torrents/info` on `qBittorrent`.
#[derive(Debug, Clone, PartialEq)]
pub struct Torrent {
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

impl Torrent {
    /// Validates the torrent's progress value is within the valid range.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidProgress`] if `progress` is outside
    /// `0.0..=1.0`.
    pub fn validate(&self) -> Result<(), DomainError> {
        if !(0.0..=1.0).contains(&self.progress) {
            return Err(DomainError::InvalidProgress {
                value: self.progress,
            });
        }
        Ok(())
    }

    /// Returns `true` if the torrent is currently downloading.
    #[must_use]
    pub fn is_downloading(&self) -> bool {
        self.state.eq_ignore_ascii_case("downloading")
            || self.state.eq_ignore_ascii_case("stalleddl")
    }

    /// Returns `true` if the torrent has completed downloading.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.state.eq_ignore_ascii_case("pausedup")
            || self.state.eq_ignore_ascii_case("uploading")
            || (self.progress - 1.0).abs() < f64::EPSILON
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_series() -> Series {
        Series {
            id: 1,
            title: "Test Show".into(),
            sort_title: "test show".into(),
            status: "continuing".into(),
            monitored: true,
            year: Some(2023),
            tvdb_id: Some(12345),
            imdb_id: Some("tt1234567".into()),
            overview: Some("A test".into()),
            genres: vec!["Drama".into()],
            path: Some("/tv/test".into()),
            quality_profile_id: Some(1),
        }
    }

    #[test]
    fn series_is_continuing() {
        assert!(sample_series().is_continuing());
    }

    #[test]
    fn series_is_not_continuing_when_ended() {
        let mut s = sample_series();
        s.status = "ended".into();
        assert!(!s.is_continuing());
    }

    #[test]
    fn series_is_tracked_when_monitored_and_has_tvdb() {
        assert!(sample_series().is_tracked());
    }

    #[test]
    fn series_is_not_tracked_when_not_monitored() {
        let mut s = sample_series();
        s.monitored = false;
        assert!(!s.is_tracked());
    }

    #[test]
    fn series_is_not_tracked_when_no_tvdb() {
        let mut s = sample_series();
        s.tvdb_id = None;
        assert!(!s.is_tracked());
    }

    #[test]
    fn command_status_is_pending_when_queued() {
        let cmd = CommandStatus {
            id: 1,
            name: "RefreshSeries".into(),
            status: "queued".into(),
        };
        assert!(cmd.is_pending());
        assert!(!cmd.is_finished());
    }

    #[test]
    fn command_status_is_finished_when_completed() {
        let cmd = CommandStatus {
            id: 1,
            name: "RefreshSeries".into(),
            status: "completed".into(),
        };
        assert!(cmd.is_finished());
        assert!(!cmd.is_pending());
    }

    #[test]
    fn command_status_is_finished_when_failed() {
        let cmd = CommandStatus {
            id: 1,
            name: "RefreshSeries".into(),
            status: "failed".into(),
        };
        assert!(cmd.is_finished());
    }

    #[test]
    fn queue_is_paused_when_paused_flag_set() {
        let q = Queue {
            status: "Downloading".into(),
            paused: true,
            noofslots: 0,
            speed: "0".into(),
            slots: vec![],
        };
        assert!(q.is_paused());
    }

    #[test]
    fn queue_is_paused_when_status_is_paused() {
        let q = Queue {
            status: "Paused".into(),
            paused: false,
            noofslots: 0,
            speed: "0".into(),
            slots: vec![],
        };
        assert!(q.is_paused());
    }

    #[test]
    fn queue_active_count_counts_only_downloading_slots() {
        let q = Queue {
            status: "Downloading".into(),
            paused: false,
            noofslots: 3,
            speed: "1 MB/s".into(),
            slots: vec![
                QueueSlot {
                    nzo_id: "1".into(),
                    filename: "a".into(),
                    status: "Downloading".into(),
                    size: "1 GB".into(),
                    sizeleft: "500 MB".into(),
                    percentage: "50".into(),
                },
                QueueSlot {
                    nzo_id: "2".into(),
                    filename: "b".into(),
                    status: "Queued".into(),
                    size: "2 GB".into(),
                    sizeleft: "2 GB".into(),
                    percentage: "0".into(),
                },
                QueueSlot {
                    nzo_id: "3".into(),
                    filename: "c".into(),
                    status: "Downloading".into(),
                    size: "3 GB".into(),
                    sizeleft: "1 GB".into(),
                    percentage: "66".into(),
                },
            ],
        };
        assert_eq!(q.active_count(), 2);
    }

    #[test]
    fn queue_slot_percentage_value_parses() {
        let slot = QueueSlot {
            nzo_id: "1".into(),
            filename: "a".into(),
            status: "Downloading".into(),
            size: "1 GB".into(),
            sizeleft: "500 MB".into(),
            percentage: "50".into(),
        };
        assert_eq!(slot.percentage_value(), Some(50.0));
    }

    #[test]
    fn queue_slot_percentage_value_returns_none_for_invalid() {
        let slot = QueueSlot {
            nzo_id: "1".into(),
            filename: "a".into(),
            status: "Downloading".into(),
            size: "1 GB".into(),
            sizeleft: "500 MB".into(),
            percentage: "N/A".into(),
        };
        assert_eq!(slot.percentage_value(), None);
    }

    #[test]
    fn torrent_validate_succeeds_for_valid_progress() {
        let t = Torrent {
            hash: "abc".into(),
            name: "test".into(),
            state: "downloading".into(),
            added_on: 0,
            size: 0,
            progress: 0.5,
            dlspeed: 0,
            upspeed: 0,
            category: "tv".into(),
            ratio: 0.0,
        };
        assert!(t.validate().is_ok());
    }

    #[test]
    fn torrent_validate_fails_for_invalid_progress() {
        let t = Torrent {
            hash: "abc".into(),
            name: "test".into(),
            state: "downloading".into(),
            added_on: 0,
            size: 0,
            progress: 1.5,
            dlspeed: 0,
            upspeed: 0,
            category: "tv".into(),
            ratio: 0.0,
        };
        assert!(t.validate().is_err());
    }

    #[test]
    fn torrent_is_downloading() {
        let t = Torrent {
            hash: "abc".into(),
            name: "test".into(),
            state: "downloading".into(),
            added_on: 0,
            size: 0,
            progress: 0.5,
            dlspeed: 0,
            upspeed: 0,
            category: "tv".into(),
            ratio: 0.0,
        };
        assert!(t.is_downloading());
    }

    #[test]
    fn torrent_is_complete_at_full_progress() {
        let t = Torrent {
            hash: "abc".into(),
            name: "test".into(),
            state: "uploading".into(),
            added_on: 0,
            size: 0,
            progress: 1.0,
            dlspeed: 0,
            upspeed: 0,
            category: "tv".into(),
            ratio: 2.0,
        };
        assert!(t.is_complete());
    }
}
