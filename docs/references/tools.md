# Tool reference

> Reference: every `MCP` tool exposed by each `mcparr` binary, grouped by
> service family. Each entry lists the tool name, its category, and the
> arguments it accepts.

Tools fall into three categories:

| Category | Meaning |
|----------|---------|
| **Query** | Read-only. Calls a `GET` endpoint and returns the upstream `JSON` as a text content block. These are advertised with `read_only_hint: true` and remain available in `--read-only` mode. |
| **MediaManagement** | Mutates the upstream library or download state (add/delete/refresh/search/rename). Blocked in `--read-only` and `media-management` access modes unless the mode allows them. |
| **Settings** | Mutates server settings (e.g. regenerate the `API` key). |

All tools return a single [`rmcp::model::Content`] text block containing
serialised `JSON`. Query tools take no arguments; their entire schema is
`{ "type": "object", "properties": {} }`. Mutating tools take one or more
required string arguments, shown in the **Arguments** column.

## Service-to-tool-family mapping

One tool implementation backs every binary that shares an API family:

| Binary(es) | Tool family | Tool count |
|-------------|-------------|------------|
| `sonarr`, `radarr`, `lidarr`, `prowlarr`, `readarr`, `whisparr` | Servarr | 30 |
| `bazarr` | Bazarr | 24 |
| `overseerr`, `seerr` | Overseerr | 17 |
| `sabnzbd` | SABnzbd | 17 |
| `kapowarr` | Kapowarr | 21 |
| `nzbget` | NZBGet | 12 |
| `mylar` | Mylar | 11 |
| `lazylibrarian` | LazyLibrarian | 12 |
| `qbittorrent` | qBittorrent | 5 |

Total: 149 tools across 15 binaries.

---

## Servarr family

Backs `sonarr`, `radarr`, `lidarr`, `prowlarr`, `readarr`, `whisparr`. All
endpoints call the `Servarr` v3 `API` (`GET /api/v3/...`).

### Query tools (no arguments)

| Tool | Description |
|------|-------------|
| `list_series` | List all monitored series from the Servarr-family instance. |
| `system_status` | Fetch system status (version, app name) from the Servarr-family instance. |
| `episodes` | List all episodes. |
| `episode_files` | List all episode files. |
| `history` | Fetch recent history (grabbed, imported, failed events). |
| `calendar` | Fetch calendar events (upcoming and recently aired episodes). |
| `wanted_missing` | Fetch wanted/missing episodes that have not been downloaded. |
| `queue` | Fetch the current activity queue (downloads in progress). |
| `logs` | Fetch recent log entries. |
| `quality_profiles` | Fetch quality profiles. |
| `tags` | Fetch all tags. |
| `notifications` | Fetch notification settings. |
| `health` | Fetch health check results. |
| `disk_space` | Fetch disk space information for media folders. |
| `commands` | Fetch currently running commands. |
| `metadata` | Fetch metadata consumer settings. |
| `import_lists` | Fetch import list configurations. |
| `manual_imports` | Fetch manual import entries. |
| `blocklist` | Fetch the blocklist of blocked releases. |
| `root_folders` | Fetch configured root folders. |
| `backups` | Fetch available database backups. |

### Query tools (with argument)

| Tool | Argument | Description |
|------|----------|-------------|
| `search` | `term` (string) | Search for new series by term. |
| `get_series` | `id` (string) | Fetch a single series by its internal ID. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `add_series` | `title` (string) | Add a new series by title and TVDb ID. |
| `update_series` | `id` (string) | Update an existing series. Pass the full series JSON object. |
| `delete_series` | `id` (string) | Delete a series by its ID. |
| `refresh_series` | `id` (string) | Trigger a refresh (disk scan) for a series by ID. |
| `search_series` | `id` (string) | Trigger an episode search for a series by ID. |
| `rename_series` | `id` (string) | Trigger a rename for a series by ID. |
| `backup` | — | Trigger a database backup. |

---

## Bazarr

Backs `bazarr`.

### Query tools

| Tool | Argument | Description |
|------|----------|-------------|
| `list_episodes` | `seriesid` (string) | List episodes with subtitles for a given series in Bazarr. |
| `list_movies` | — | List all movies with subtitles in Bazarr. |
| `list_series` | — | List all series in Bazarr. |
| `wanted_episodes` | — | List episodes with missing wanted subtitles in Bazarr. |
| `wanted_movies` | — | List movies with missing wanted subtitles in Bazarr. |
| `episode_history` | — | List episode subtitle download history in Bazarr. |
| `movie_history` | — | List movie subtitle download history in Bazarr. |
| `system_status` | — | Fetch Bazarr system status (versions, environment). |
| `languages` | — | List configured subtitle languages in Bazarr. |
| `language_profiles` | — | List language profiles in Bazarr. |
| `providers` | — | List subtitle provider status in Bazarr. |
| `history_stats` | — | Fetch subtitle download history statistics from Bazarr. |
| `system_health` | — | List health issues in Bazarr. |
| `system_jobs` | — | List scheduled and running jobs in Bazarr. |
| `badges` | — | Fetch badge counts (wanted episodes/movies, provider issues, health) from Bazarr. |
| `search` | `query` (string) | Search for series or movies by name in Bazarr. |
| `system_releases` | — | Fetch the latest Bazarr releases from GitHub. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `download_episode_subtitle` | `seriesid` (string) | Search and download a subtitle for a specific episode in Bazarr. Value is comma-separated: `seriesid,episodeid,language[,forced][,hi]` e.g. `"42,100,en,true,false"`. |
| `download_movie_subtitle` | `radarrid` (string) | Search and download a subtitle for a specific movie in Bazarr. Value is comma-separated: `radarrid,language[,forced][,hi]` e.g. `"10,en,false,false"`. |
| `delete_episode_subtitle` | `seriesid` (string) | Delete a subtitle file for a specific episode in Bazarr. Value is comma-separated: `seriesid,episodeid,language,forced,hi,path`. |
| `delete_movie_subtitle` | `radarrid` (string) | Delete a subtitle file for a specific movie in Bazarr. Value is comma-separated: `radarrid,language,forced,hi,path`. |
| `series_action` | `seriesid` (string) | Run an action on a series in Bazarr (scan-disk, search-missing, search-wanted, sync). Value is comma-separated: `seriesid,action` e.g. `"42,search-missing"`. |
| `movie_action` | `radarrid` (string) | Run an action on a movie in Bazarr (scan-disk, search-missing, search-wanted, sync). Value is comma-separated: `radarrid,action` e.g. `"10,scan-disk"`. |
| `reset_providers` | — | Reset all throttled subtitle providers in Bazarr. |

---

## Overseerr

Backs `overseerr` and `seerr`. Endpoints call `GET /api/v1/...`.

### Query tools

| Tool | Argument | Description |
|------|----------|-------------|
| `status` | — | Fetch server status (version, app name) from the Overseerr/Seerr instance. |
| `requests` | — | List all media requests. |
| `request_count` | — | Fetch request counts (pending, approved, etc.). |
| `search` | `query` (string) | Search for media by term. |
| `discover_movies` | — | Discover movies. |
| `discover_tv` | — | Discover TV shows. |
| `discover_trending` | — | Discover trending media. |
| `get_movie` | `movieId` (string) | Fetch details for a single movie by its TMDB ID. |
| `get_tv` | `tvId` (string) | Fetch details for a single TV show by its TMDB ID. |
| `get_person` | `personId` (string) | Fetch details for a person by their TMDB ID. |
| `media` | — | List all media known to the instance. |
| `users` | — | List all users. |
| `main_settings` | — | Fetch main settings. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `submit_request` | `mediaType` (string) | Submit a new media request. Requires `mediaType` (`'movie'` or `'tv'`) and `mediaId` (TMDB ID). |
| `delete_request` | `id` (string) | Delete a media request by its request ID. |
| `retry_request` | `id` (string) | Retry a failed media request by its request ID. |

### Settings tools

| Tool | Argument | Description |
|------|----------|-------------|
| `regenerate_api_key` | — | Regenerate the API key. |

---

## SABnzbd

Backs `sabnzbd`. Endpoints call `GET /api?...&output=json`.

### Query tools

| Tool | Argument | Description |
|------|----------|-------------|
| `queue_status` | — | Fetch the current download queue from the SABnzbd instance. |
| `get_history` | — | Fetch the download history from the SABnzbd instance. |
| `get_server_stats` | — | Fetch per-server download statistics from SABnzbd. |
| `get_full_status` | — | Fetch the full status object (speed, disk space, queue summary) from SABnzbd. |
| `get_version` | — | Fetch the SABnzbd version string. |
| `get_config` | — | Fetch the SABnzbd configuration tree. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `add_nzb` | `url` (string) | Add an NZB download by its URL. |
| `delete_job` | `nzo_id` (string) | Delete a job from the SABnzbd download queue. |
| `retry_job` | `nzo_id` (string) | Retry a failed job in SABnzbd. |
| `set_speed_limit` | `limit` (string) | Set the SABnzbd download speed limit (kilobytes per second, e.g. `"500"`). |
| `toggle_pause` | `nzo_id` (string) | Pause a single job in the SABnzbd queue. |
| `change_complete_action` | `action` (string) | Change the post-complete action for a job in the SABnzbd queue. |
| `pause_queue` | — | Pause the entire SABnzbd download queue. |
| `resume_queue` | — | Resume the SABnzbd download queue after it has been paused. |
| `purge_queue` | — | Purge the entire SABnzbd download queue, removing all jobs. |
| `restart_repair` | — | Restart SABnzbd and trigger a queue repair. |
| `shutdown_restart` | — | Restart the SABnzbd service. |

---

## Kapowarr

Backs `kapowarr`.

### Query tools

| Tool | Argument | Description |
|------|----------|-------------|
| `list_volumes` | — | List all comic volumes in the Kapowarr library. |
| `search_volumes` | `query` (string) | Search the Kapowarr volume library by query. |
| `get_volume` | `id` (string) | Fetch details for a single volume in Kapowarr. |
| `volume_stats` | — | Fetch volume statistics from the Kapowarr library. |
| `get_issue` | `id` (string) | Fetch details for a single issue in Kapowarr. |
| `search_cv` | `query` (string) | Search Comic Vine for volumes by query in Kapowarr. |
| `list_credentials` | — | List stored credentials (service accounts) in Kapowarr. |
| `list_tasks` | — | List scheduled and running tasks in Kapowarr. |
| `task_history` | — | Fetch task history from Kapowarr. |
| `task_planning` | — | Fetch task scheduling/planning info from Kapowarr. |
| `about` | — | Fetch system about info from Kapowarr. |
| `root_folders` | — | List configured root folders in Kapowarr. |
| `activity_queue` | — | Fetch the activity/download queue from Kapowarr. |
| `activity_history` | — | Fetch activity/download history from Kapowarr. |
| `blocklist` | — | List the blocklist in Kapowarr. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `add_volume` | `comicvine_id` (string) | Add a volume to Kapowarr by ComicVine ID and root folder. |
| `delete_volume` | `id` (string) | Delete a volume from Kapowarr by its ID. |
| `refresh_volume` | `id` (string) | Trigger a refresh-and-scan task for a volume in Kapowarr. |
| `search_volume` | `id` (string) | Trigger an auto-search task for a volume in Kapowarr. |
| `check_auth` | — | Verify the Kapowarr API key is valid. |
| `regenerate_api_key` | — | Regenerate the Kapowarr API key. |

---

## NZBGet

Backs `nzbget`.

### Query tools

| Tool | Argument | Description |
|------|----------|-------------|
| `status` | — | Fetch the NZBGet server status (speed, remaining size, free disk space). |
| `list_groups` | — | List active download groups from the NZBGet instance. |
| `get_history` | — | Fetch the download history (completed and failed) from NZBGet. |
| `load_log` | — | Fetch recent log entries from the NZBGet instance. |
| `get_config` | — | Fetch the NZBGet configuration values. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `append_nzb` | `filename` (string), `content` (string) | Add an NZB file to the NZBGet download queue. `filename` is the queue name (e.g. `"movie.nzb"`); `content` is the full NZB file body (XML). |
| `pause_group` | `nzb_id` (string) | Pause a single download group in NZBGet by its NZBID. |
| `resume_group` | `nzb_id` (string) | Resume a single download group in NZBGet by its NZBID. |
| `delete_group` | `nzb_id` (string) | Delete a download group from NZBGet by its NZBID. |
| `pause_download` | — | Pause all downloads in NZBGet. |
| `resume_download` | — | Resume all downloads in NZBGet. |
| `scan` | — | Scan the NZB directory for new NZB files. |

---

## Mylar

Backs `mylar`.

### Query tools

| Tool | Argument | Description |
|------|----------|-------------|
| `list_comics` | — | List all comics monitored by the Mylar3 instance. |
| `get_comic` | `id` (string) | Fetch details for a single comic in Mylar3. ID is the ComicVine volume ID. |
| `list_issues` | `id` (string) | List all issues for a comic in Mylar3. ID is the ComicVine volume ID. |
| `list_wanted` | — | List comics currently marked as wanted in Mylar3. |
| `history` | — | List download history from the Mylar3 instance. |
| `logs` | — | Fetch recent log entries from the Mylar3 instance. |
| `search` | `name` (string) | Search Comic Vine for a comic by name in Mylar3. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `add_comic` | `id` (string) | Add a comic to Mylar3 by ComicVine ID. |
| `queue_comic` | `id` (string) | Queue a comic for download in Mylar3. ID is the ComicVine volume ID. |
| `search_wanted` | — | Force a search for all wanted comics in Mylar3. |
| `refresh_comic` | `id` (string) | Refresh (reload) a comic in Mylar3. ID is the ComicVine volume ID. |

---

## LazyLibrarian

Backs `lazylibrarian`.

### Query tools

| Tool | Argument | Description |
|------|----------|-------------|
| `list_authors` | — | List all authors tracked by the LazyLibrarian instance. |
| `list_books` | — | List all books in the LazyLibrarian database. |
| `list_wanted` | — | List books currently marked as wanted in LazyLibrarian. |
| `list_magazines` | — | List magazines tracked by the LazyLibrarian instance. |
| `version` | — | Fetch version information from the LazyLibrarian instance. |
| `stats` | — | Fetch database statistics from the LazyLibrarian instance. |
| `search` | `term` (string) | Search for books or authors by term in LazyLibrarian. |

### Media-management tools

| Tool | Argument | Description |
|------|----------|-------------|
| `add_author` | `name` (string) | Add an author to LazyLibrarian by name. |
| `queue_book` | `id` (string) | Mark a book as wanted in LazyLibrarian. ID is the internal book identifier. |
| `search_wanted` | — | Force a search for all wanted books in LazyLibrarian. |
| `refresh_author` | `name` (string) | Refresh (reload) an author in LazyLibrarian. |
| `restart` | — | Restart the LazyLibrarian service. |

---

## qBittorrent

Backs `qbittorrent`. Authenticates with username/password before each call.

| Tool | Category | Argument | Description |
|------|----------|----------|-------------|
| `list_torrents` | Query | — | List all torrents from the qBittorrent instance (authenticates first). |
| `add_torrent` | MediaManagement | `url` (string) | Add a torrent by magnet link or torrent file URL. |
| `pause_torrent` | MediaManagement | `hash` (string) | Pause a torrent by its info hash. |
| `resume_torrent` | MediaManagement | `hash` (string) | Resume a paused torrent by its info hash. |
| `delete_torrent` | MediaManagement | `hash` (string) | Delete a torrent by its info hash. |

---

## Response shape

Every tool returns a `tools/call` result with a single text content block:

```json,skip()
{
  "content": [
    {
      "type": "text",
      "text": "<serialised JSON from the upstream API>"
    }
  ],
  "isError": false
}
```

The `text` field contains the upstream `JSON` response, pretty-printed. On
failure the result carries `isError: true` with the error message in the text
block (see the per-binary error references, e.g.
[lidarr-mcparr](lidarr-mcparr-errors.md), and
[troubleshooting](troubleshooting.md)).
