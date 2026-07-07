//! `Servarr` (`Sonarr`/`Radarr`/`Lidarr`/`Prowlarr`) fixture structs.
//!
//! These mirror the shapes returned by the `/api/v3/series` and
//! `/api/v3/system/status` endpoints.

use serde::Serialize;

/// Per-season statistics, as reported by a `Servarr` `/series` response.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonStatistics {
    /// Total number of episodes in the season.
    pub episode_count: u32,
    /// Number of episodes with an associated file.
    pub episode_file_count: u32,
    /// Percentage of episodes present, expressed as `0.0`–`100.0`.
    pub percent_of_episodes: f64,
}

/// A single season entry within a `Servarr` series object.
#[derive(Debug, Serialize)]
pub struct Season {
    /// One-based season number.
    #[serde(rename = "seasonNumber")]
    pub number: u32,
    /// Whether the season is monitored for download.
    pub monitored: bool,
    /// Aggregate statistics for the season.
    pub statistics: SeasonStatistics,
}

/// A series object as returned by `GET /api/v3/series`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Series {
    /// Internal `Servarr` identifier.
    pub id: i64,
    /// Human-readable series title.
    pub title: String,
    /// Lower-cased title used for sorting.
    pub sort_title: String,
    /// Lifecycle status, e.g. `continuing` or `ended`.
    pub status: String,
    /// Whether the series is monitored.
    pub monitored: bool,
    /// Release year of the first episode.
    pub year: u32,
    /// The `TVDB` identifier for the series.
    pub tvdb_id: u32,
    /// The `IMDb` identifier for the series.
    pub imdb_id: String,
    /// Origin network or streaming service.
    pub network: String,
    /// Short prose description.
    pub overview: String,
    /// Genre tags.
    pub genres: Vec<String>,
    /// On-disk path of the series library.
    pub path: String,
    /// Identifier of the configured quality profile.
    pub quality_profile_id: u32,
    /// Per-season metadata.
    pub seasons: Vec<Season>,
}

/// System status object as returned by `GET /api/v3/system/status`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    /// Application version string.
    pub version: String,
    /// Application name, e.g. `Sonarr`.
    pub app_name: String,
    /// Path to the application data directory.
    pub app_data: String,
    /// Whether the instance is running on `Windows`.
    pub is_windows: bool,
}

/// Command status object as returned by `POST /api/v3/command`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandStatus {
    /// Command identifier assigned by the upstream.
    pub id: i64,
    /// Command name, e.g. `RefreshSeries`.
    pub name: String,
    /// Execution status (`queued`, `started`, …).
    pub status: String,
}

/// Construct the default series fixture array.
#[must_use]
pub fn series_fixtures() -> Vec<Series> {
    vec![Series {
        id: 1,
        title: "Test Show".to_string(),
        sort_title: "test show".to_string(),
        status: "continuing".to_string(),
        monitored: true,
        year: 2023,
        tvdb_id: 12345,
        imdb_id: "tt1234567".to_string(),
        network: "ABC".to_string(),
        overview: "A test show".to_string(),
        genres: vec!["Drama".to_string()],
        path: "/tv/test-show".to_string(),
        quality_profile_id: 1,
        seasons: vec![Season {
            number: 1,
            monitored: true,
            statistics: SeasonStatistics {
                episode_count: 10,
                episode_file_count: 8,
                percent_of_episodes: 80.0,
            },
        }],
    }]
}

/// Construct the default system-status fixture.
#[must_use]
pub fn system_status_fixture() -> SystemStatus {
    SystemStatus {
        version: "4.0.0.0".to_string(),
        app_name: "Sonarr".to_string(),
        app_data: "/config".to_string(),
        is_windows: false,
    }
}

/// Construct the default command-status fixture.
#[must_use]
pub fn command_fixture() -> CommandStatus {
    CommandStatus {
        id: 1,
        name: "RefreshSeries".to_string(),
        status: "queued".to_string(),
    }
}
