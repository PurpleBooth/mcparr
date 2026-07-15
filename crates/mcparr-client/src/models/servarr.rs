//! `serde` `DTO`s for the shared `Servarr` (`Sonarr` / `Radarr` / `Lidarr` /
//! `Prowlarr`) `REST` contract.
//!
//! These structs mirror the `JSON` wire format and convert to and from the
//! pure domain types in [`mcparr_domain`].

use mcparr_domain::{CommandStatus, Series, SystemStatus};
use serde::{Deserialize, Serialize};

/// `DTO` for a single series entry from `GET /api/v3/series`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesDto {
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

impl From<SeriesDto> for Series {
    fn from(dto: SeriesDto) -> Self {
        Self {
            id: dto.id,
            title: dto.title,
            sort_title: dto.sort_title,
            status: dto.status,
            monitored: dto.monitored,
            year: dto.year,
            tvdb_id: dto.tvdb_id,
            imdb_id: dto.imdb_id,
            overview: dto.overview,
            genres: dto.genres,
            path: dto.path,
            quality_profile_id: dto.quality_profile_id,
        }
    }
}

impl From<Series> for SeriesDto {
    fn from(domain: Series) -> Self {
        Self {
            id: domain.id,
            title: domain.title,
            sort_title: domain.sort_title,
            status: domain.status,
            monitored: domain.monitored,
            year: domain.year,
            tvdb_id: domain.tvdb_id,
            imdb_id: domain.imdb_id,
            overview: domain.overview,
            genres: domain.genres,
            path: domain.path,
            quality_profile_id: domain.quality_profile_id,
        }
    }
}

/// `DTO` for command status payload from `POST /api/v3/command`.
///
/// When a command (e.g. `RefreshSeries`) is posted, the upstream returns the
/// command's identifier, name, and current execution status.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandStatusDto {
    /// Identifier assigned by the upstream to this command invocation.
    pub id: i64,
    /// Command name, e.g. `RefreshSeries`.
    pub name: String,
    /// Execution status reported by the upstream (`queued`, `started`, …).
    pub status: String,
}

impl From<CommandStatusDto> for CommandStatus {
    fn from(dto: CommandStatusDto) -> Self {
        Self {
            id: dto.id,
            name: dto.name,
            status: dto.status,
        }
    }
}

impl From<CommandStatus> for CommandStatusDto {
    fn from(domain: CommandStatus) -> Self {
        Self {
            id: domain.id,
            name: domain.name,
            status: domain.status,
        }
    }
}

/// `DTO` for `System` status payload from `GET /api/v3/system/status`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatusDto {
    /// Upstream software version string.
    pub version: String,
    /// Human-readable application name (`appName` in the upstream `JSON`).
    pub app_name: String,
    /// Filesystem path to the application data directory (`appData`).
    pub app_data: Option<String>,
    /// Whether the upstream reports itself as running on `Windows` (`isWindows`).
    pub is_windows: bool,
}

impl From<SystemStatusDto> for SystemStatus {
    fn from(dto: SystemStatusDto) -> Self {
        Self {
            version: dto.version,
            app_name: dto.app_name,
            app_data: dto.app_data,
            is_windows: dto.is_windows,
        }
    }
}

impl From<SystemStatus> for SystemStatusDto {
    fn from(domain: SystemStatus) -> Self {
        Self {
            version: domain.version,
            app_name: domain.app_name,
            app_data: domain.app_data,
            is_windows: domain.is_windows,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SeriesDto, SystemStatusDto};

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
        let series: SeriesDto = serde_json::from_str(json)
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
        let series: SeriesDto = serde_json::from_str(json)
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
        let status: SystemStatusDto = serde_json::from_str(json)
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

    #[test]
    fn series_dto_round_trips_through_domain() {
        let dto = SeriesDto {
            id: 1,
            title: "Test".into(),
            sort_title: "test".into(),
            status: "continuing".into(),
            monitored: true,
            year: Some(2023),
            tvdb_id: Some(123),
            imdb_id: Some("tt1".into()),
            overview: Some("desc".into()),
            genres: vec!["Drama".into()],
            path: Some("/tv/test".into()),
            quality_profile_id: Some(2),
        };
        let domain: mcparr_domain::Series = dto.clone().into();
        let back: SeriesDto = domain.into();
        assert_eq!(dto, back, "DTO should round-trip through the domain type");
    }

    #[test]
    fn command_status_dto_round_trips_through_domain() {
        let dto = super::CommandStatusDto {
            id: 1,
            name: "RefreshSeries".into(),
            status: "queued".into(),
        };
        let domain: mcparr_domain::CommandStatus = dto.clone().into();
        let back: super::CommandStatusDto = domain.into();
        assert_eq!(dto, back, "DTO should round-trip through the domain type");
    }

    #[test]
    fn system_status_dto_round_trips_through_domain() {
        let dto = SystemStatusDto {
            version: "4.0.0.0".into(),
            app_name: "Sonarr".into(),
            app_data: Some("/config".into()),
            is_windows: false,
        };
        let domain: mcparr_domain::SystemStatus = dto.clone().into();
        let back: SystemStatusDto = domain.into();
        assert_eq!(dto, back, "DTO should round-trip through the domain type");
    }
}
