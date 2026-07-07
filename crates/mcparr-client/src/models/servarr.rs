//! `serde` models for the shared `Servarr` (`Sonarr` / `Radarr` / `Lidarr` /
//! `Prowlarr`) `REST` contract.

use serde::{Deserialize, Serialize};

/// A single series entry from `GET /api/v3/series`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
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

/// Command status payload from `POST /api/v3/command`.
///
/// When a command (e.g. `RefreshSeries`) is posted, the upstream returns the
/// command's identifier, name, and current execution status.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandStatus {
    /// Identifier assigned by the upstream to this command invocation.
    pub id: i64,
    /// Command name, e.g. `RefreshSeries`.
    pub name: String,
    /// Execution status reported by the upstream (`queued`, `started`, …).
    pub status: String,
}

/// `System` status payload from `GET /api/v3/system/status`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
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

#[cfg(test)]
mod tests {
    use super::{Series, SystemStatus};

    #[test]
    fn deserialises_a_series_with_optional_fields_present() {
        let json = r#"{
            "id": 42,
            "title": "The Expanse",
            "sortTitle": "expanse",
            "status": "continuing",
            "monitored": true,
            "year": 2015,
            "tvdbId": 280619,
            "imdbId": "tt3230854",
            "overview": "A thriller set two hundred years in the future.",
            "genres": ["Drama", "Science Fiction"],
            "path": "/tv/The Expanse",
            "qualityProfileId": 4
        }"#;
        let series: Series = serde_json::from_str(json)
            .expect("a fully-populated series object should round-trip through serde");
        assert_eq!(
            series.id, 42,
            "the id field should map from the JSON number"
        );
        assert_eq!(
            series.title, "The Expanse",
            "the title field should map from the JSON string"
        );
        assert!(
            series.monitored,
            "monitored should be true when the JSON value is true"
        );
        assert_eq!(
            series.tvdb_id,
            Some(280_619),
            "tvdbId should deserialise into tvdb_id"
        );
        assert_eq!(
            series.genres,
            ["Drama", "Science Fiction"],
            "genres should deserialise as a string array"
        );
        assert_eq!(
            series.quality_profile_id,
            Some(4),
            "qualityProfileId should deserialise into quality_profile_id"
        );
    }

    #[test]
    fn deserialises_a_series_with_optional_fields_absent() {
        let json = r#"{
            "id": 7,
            "title": "Mystery Show",
            "sortTitle": "mystery show",
            "status": "upcoming",
            "monitored": false,
            "genres": []
        }"#;
        let series: Series = serde_json::from_str(json)
            .expect("a minimally-populated series object should round-trip through serde");
        assert!(
            !series.monitored,
            "monitored should be false when the JSON value is false"
        );
        assert!(
            series.year.is_none(),
            "year should default to None when absent"
        );
        assert!(
            series.tvdb_id.is_none(),
            "tvdbId should default to None when absent"
        );
        assert!(
            series.imdb_id.is_none(),
            "imdbId should default to None when absent"
        );
        assert!(
            series.path.is_none(),
            "path should default to None when absent"
        );
        assert!(
            series.genres.is_empty(),
            "an empty genres array should round-trip as an empty Vec"
        );
    }

    #[test]
    fn deserialises_system_status() {
        let json = r#"{
            "version": "4.0.9.2292",
            "appName": "Sonarr",
            "appData": "/config",
            "isWindows": false
        }"#;
        let status: SystemStatus = serde_json::from_str(json)
            .expect("a system/status object should round-trip through serde");
        assert_eq!(
            status.version, "4.0.9.2292",
            "version should map from the JSON string"
        );
        assert_eq!(
            status.app_name, "Sonarr",
            "appName should deserialise into app_name"
        );
        assert_eq!(
            status.app_data.as_deref(),
            Some("/config"),
            "appData should deserialise into app_data"
        );
        assert!(
            !status.is_windows,
            "isWindows=false should deserialise into is_windows=false"
        );
    }
}
