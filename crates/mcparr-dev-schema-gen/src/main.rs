//! `mcparr-schema-gen` binary — regenerate contract-validation `JSON` schemas
//! from upstream `OpenAPI` 3.0 specs.
//!
//! Run via `just refresh-schemas`.

use mcparr_dev_schema_gen::{build_schema, fetch_json, write_schema};
use miette::Result;

/// Output directory for the generated schema files (relative to the workspace
/// root).
const OUTPUT_DIR: &str = "../mcparr-client/tests/schemas";

/// Raw `URL` of the canonical `Sonarr` `OpenAPI` 3.0 spec (shared contract
/// across the `Servarr` family).
const SONARR_OPENAPI_URL: &str =
    "https://raw.githubusercontent.com/Sonarr/Sonarr/develop/src/Sonarr.Api.V3/openapi.json";

/// Process entry point.
fn main() -> Result<()> {
    println!("Fetching {SONARR_OPENAPI_URL} ...");
    let spec = fetch_json(SONARR_OPENAPI_URL)?;

    let series_schema = build_schema(
        &spec,
        "SeriesResource",
        "https://mcparr/schemas/servarr-series.json",
        "Shape of a series object from GET /api/v3/series. Auto-generated from \
         the Sonarr OpenAPI 3.0 spec (SeriesResource). Shared across the \
         Servarr family.",
    )?;
    write_schema(OUTPUT_DIR, "servarr-series.json", &series_schema)?;

    let status_schema = build_schema(
        &spec,
        "SystemResource",
        "https://mcparr/schemas/servarr-system-status.json",
        "Shape of the system status object from GET /api/v3/system/status. \
         Auto-generated from the Sonarr OpenAPI 3.0 spec (SystemResource).",
    )?;
    write_schema(OUTPUT_DIR, "servarr-system-status.json", &status_schema)?;

    println!(
        "\nNote: qbittorrent-torrent.json and sabnzbd-queue.json are \
         hand-authored (no upstream spec) and were not changed.",
    );

    Ok(())
}
