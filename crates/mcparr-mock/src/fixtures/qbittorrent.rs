//! `qBittorrent` Web `API` fixture structs.
//!
//! These mirror the shapes returned by the `/api/v2/torrents/info` endpoint and
//! the plain-text replies from `/api/v2/auth/login`.

use serde::Serialize;

/// A torrent object as returned by `GET /api/v2/torrents/info`.
#[derive(Debug, Serialize)]
pub struct Torrent {
    /// `BitTorrent` info-hash.
    pub hash: String,
    /// Display name of the torrent.
    pub name: String,
    /// Transfer state, e.g. `downloading`.
    pub state: String,
    /// Unix timestamp at which the torrent was added.
    pub added_on: i64,
    /// Total size in bytes.
    pub size: i64,
    /// Download progress as `0.0`–`1.0`.
    pub progress: f64,
    /// Current download speed in bytes/second.
    pub dlspeed: i64,
    /// Current upload speed in bytes/second.
    pub upspeed: i64,
    /// Assigned category label.
    pub category: String,
    /// Current share ratio.
    pub ratio: f64,
}

/// Construct the default torrent fixture array.
#[must_use]
pub fn torrent_fixtures() -> Vec<Torrent> {
    vec![Torrent {
        hash: "a1b2c3d4e5f6".to_string(),
        name: "test.torrent".to_string(),
        state: "downloading".to_string(),
        added_on: 1_700_000_000,
        size: 1_000_000_000,
        progress: 0.5,
        dlspeed: 500_000,
        upspeed: 10000,
        category: "tv".to_string(),
        ratio: 1.2,
    }]
}

// ---- Raw JSON fixtures for passthrough endpoints ----

use serde_json::json;

/// Construct the torrent-properties fixture as raw `JSON`.
#[must_use]
pub fn torrent_properties_fixture() -> serde_json::Value {
    json!({
        "save_path": "/downloads/tv",
        "creation_date": 1_700_000_000_i64,
        "comment": "Test torrent comment",
        "total_uploaded": 500_000_000_i64,
        "total_downloaded": 1_000_000_000_i64,
        "seeding_time": 3600_i64
    })
}

/// Construct the torrent-files fixture as a raw `JSON` array.
#[must_use]
pub fn torrent_files_fixture() -> serde_json::Value {
    json!([
        {
            "index": 0,
            "name": "episode1.mkv",
            "size": 500_000_000_i64,
            "progress": 1.0_f64,
            "priority": 1,
            "is_seed": true
        },
        {
            "index": 1,
            "name": "episode2.mkv",
            "size": 500_000_000_i64,
            "progress": 0.5_f64,
            "priority": 1,
            "is_seed": false
        }
    ])
}

/// Construct the torrent-trackers fixture as a raw `JSON` array.
#[must_use]
pub fn torrent_trackers_fixture() -> serde_json::Value {
    json!([
        {
            "url": "https://tracker.example.com/announce",
            "status": 2,
            "tier": 0,
            "num_peers": 10,
            "num_seeds": 5,
            "num_leeches": 5,
            "msg": ""
        }
    ])
}

/// Construct the torrent-peers fixture as raw `JSON`.
#[must_use]
pub fn torrent_peers_fixture() -> serde_json::Value {
    json!({
        "full_update": true,
        "show_flags": true,
        "rid": 1,
        "peers": {
            "1.2.3.4:6881": {
                "client": "qBittorrent/4.6.0",
                "connection": "peer_connection",
                "country": "United States",
                "country_code": "US",
                "down_speed": 100_000,
                "up_speed": 50_000,
                "progress": 0.8,
                "relevance": 100.0
            }
        }
    })
}

/// Construct the categories fixture as raw `JSON`.
#[must_use]
pub fn categories_fixture() -> serde_json::Value {
    json!({
        "tv": {
            "name": "tv",
            "savePath": "/downloads/tv"
        },
        "movies": {
            "name": "movies",
            "savePath": "/downloads/movies"
        }
    })
}

/// Construct the transfer-info fixture as raw `JSON`.
#[must_use]
pub fn transfer_info_fixture() -> serde_json::Value {
    json!({
        "dl_info_speed": 500_000_i64,
        "dl_info_data": 1_000_000_000_i64,
        "up_info_speed": 50_000_i64,
        "up_info_data": 200_000_000_i64,
        "dl_rate_limit": 0,
        "up_rate_limit": 0,
        "connection_status": "connected"
    })
}

/// Construct the speed-limits-mode fixture as raw `JSON`.
///
/// Returns `0` when alternative speed limits are disabled.
#[must_use]
pub fn speed_limits_mode_fixture() -> serde_json::Value {
    json!(0)
}

/// Construct the preferences fixture as raw `JSON`.
#[must_use]
pub fn preferences_fixture() -> serde_json::Value {
    json!({
        "dl_limit": 0,
        "up_limit": 0,
        "web_ui_port": 8080,
        "language": "en",
        "save_path": "/downloads",
        "max_connec": 500,
        "max_connec_per_torrent": 100
    })
}

/// Construct the app-version fixture as raw `JSON`.
#[must_use]
pub fn app_version_fixture() -> serde_json::Value {
    json!("v4.6.2")
}

/// Construct the `Web API` version fixture as raw `JSON`.
#[must_use]
pub fn webapi_version_fixture() -> serde_json::Value {
    json!("2.10.0")
}

/// Construct the build-info fixture as raw `JSON`.
#[must_use]
pub fn build_info_fixture() -> serde_json::Value {
    json!({
        "qt": "6.6.0",
        "libtorrent": "2.0.9.0",
        "boost": "1.83.0",
        "openssl": "3.1.4",
        "zlib": "1.3",
        "bitness": 64
    })
}

/// Construct the `RSS` items fixture as raw `JSON`.
#[must_use]
pub fn rss_items_fixture() -> serde_json::Value {
    json!({
        "tv-feeds": {
            "isFolder": false,
            "uid": "feed1",
            "url": "https://rss.example.com/tv",
            "title": "TV RSS Feed",
            "articles": [
                {
                    "id": "article1",
                    "title": "New Episode",
                    "description": "A new episode",
                    "date": "Wed, 24 Jan 2024 10:00:00 +0000"
                }
            ]
        }
    })
}

/// Construct the search-start fixture as raw `JSON`.
#[must_use]
pub fn search_start_fixture() -> serde_json::Value {
    json!({
        "id": 42
    })
}
