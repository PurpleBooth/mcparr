# radarr-mcparr tools

Tools exposed by the radarr-mcparr server, bridging Radarr (Servarr family).

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `RADARR_MODE=read-only`, only query tools are advertised:

``` shell,script(name="radarr-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | RADARR_MODE=read-only RADARR_URL=http://radarr:7878 RADARR_API_KEY=x radarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="radarr-tools-read-only",stream=stdout)
list_series — List all monitored series from the Servarr-family instance.
system_status — Fetch system status (version, app name) from the Servarr-family instance.
episodes — List all episodes.
episode_files — List all episode files.
history — Fetch recent history (grabbed, imported, failed events).
calendar — Fetch calendar events (upcoming and recently aired episodes).
wanted_missing — Fetch wanted/missing episodes that have not been downloaded.
queue — Fetch the current activity queue (downloads in progress).
logs — Fetch recent log entries.
quality_profiles — Fetch quality profiles.
tags — Fetch all tags.
notifications — Fetch notification settings.
health — Fetch health check results.
disk_space — Fetch disk space information for media folders.
commands — Fetch currently running commands.
metadata — Fetch metadata consumer settings.
import_lists — Fetch import list configurations.
manual_imports — Fetch manual import entries.
blocklist — Fetch the blocklist of blocked releases.
root_folders — Fetch configured root folders.
backups — Fetch available database backups.
search (term) — Search for new series by term. — required: term
get_series (id) — Fetch a single series by its internal ID. — required: id
```

## Media-management mode

With `RADARR_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="radarr-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | RADARR_MODE=media-management RADARR_URL=http://radarr:7878 RADARR_API_KEY=x radarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="radarr-tools-media-management",stream=stdout)
list_series — List all monitored series from the Servarr-family instance.
system_status — Fetch system status (version, app name) from the Servarr-family instance.
episodes — List all episodes.
episode_files — List all episode files.
history — Fetch recent history (grabbed, imported, failed events).
calendar — Fetch calendar events (upcoming and recently aired episodes).
wanted_missing — Fetch wanted/missing episodes that have not been downloaded.
queue — Fetch the current activity queue (downloads in progress).
logs — Fetch recent log entries.
quality_profiles — Fetch quality profiles.
tags — Fetch all tags.
notifications — Fetch notification settings.
health — Fetch health check results.
disk_space — Fetch disk space information for media folders.
commands — Fetch currently running commands.
metadata — Fetch metadata consumer settings.
import_lists — Fetch import list configurations.
manual_imports — Fetch manual import entries.
blocklist — Fetch the blocklist of blocked releases.
root_folders — Fetch configured root folders.
backups — Fetch available database backups.
search (term) — Search for new series by term. — required: term
get_series (id) — Fetch a single series by its internal ID. — required: id
delete_series (id) — Delete a series by its ID. — required: id
refresh_series (id) — Trigger a refresh (disk scan) for a series by ID. — required: id
search_series (id) — Trigger an episode search for a series by ID. — required: id
rename_series (id) — Trigger a rename for a series by ID. — required: id
add_series (title) — Add a new series by title and TVDb ID. — required: title
update_series (id) — Update an existing series. Pass the full series JSON object. — required: id
backup — Trigger a database backup.
```

## Full mode

With the default `RADARR_MODE=full`, every tool is advertised:

``` shell,script(name="radarr-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | RADARR_URL=http://radarr:7878 RADARR_API_KEY=x radarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="radarr-tools-full",stream=stdout)
list_series — List all monitored series from the Servarr-family instance.
system_status — Fetch system status (version, app name) from the Servarr-family instance.
episodes — List all episodes.
episode_files — List all episode files.
history — Fetch recent history (grabbed, imported, failed events).
calendar — Fetch calendar events (upcoming and recently aired episodes).
wanted_missing — Fetch wanted/missing episodes that have not been downloaded.
queue — Fetch the current activity queue (downloads in progress).
logs — Fetch recent log entries.
quality_profiles — Fetch quality profiles.
tags — Fetch all tags.
notifications — Fetch notification settings.
health — Fetch health check results.
disk_space — Fetch disk space information for media folders.
commands — Fetch currently running commands.
metadata — Fetch metadata consumer settings.
import_lists — Fetch import list configurations.
manual_imports — Fetch manual import entries.
blocklist — Fetch the blocklist of blocked releases.
root_folders — Fetch configured root folders.
backups — Fetch available database backups.
search (term) — Search for new series by term. — required: term
get_series (id) — Fetch a single series by its internal ID. — required: id
delete_series (id) — Delete a series by its ID. — required: id
refresh_series (id) — Trigger a refresh (disk scan) for a series by ID. — required: id
search_series (id) — Trigger an episode search for a series by ID. — required: id
rename_series (id) — Trigger a rename for a series by ID. — required: id
add_series (title) — Add a new series by title and TVDb ID. — required: title
update_series (id) — Update an existing series. Pass the full series JSON object. — required: id
backup — Trigger a database backup.
```

## Task documents

- [list_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/list_series.md)
- [system_status](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/system_status.md)
- [episodes](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/episodes.md)
- [episode_files](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/episode_files.md)
- [history](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/history.md)
- [calendar](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/calendar.md)
- [wanted_missing](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/wanted_missing.md)
- [queue](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/queue.md)
- [logs](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/logs.md)
- [quality_profiles](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/quality_profiles.md)
- [tags](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/tags.md)
- [notifications](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/notifications.md)
- [health](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/health.md)
- [disk_space](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/disk_space.md)
- [commands](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/commands.md)
- [metadata](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/metadata.md)
- [import_lists](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/import_lists.md)
- [manual_imports](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/manual_imports.md)
- [blocklist](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/blocklist.md)
- [root_folders](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/root_folders.md)
- [backups](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/backups.md)
- [search](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/search.md)
- [get_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/get_series.md)
- [delete_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/delete_series.md)
- [refresh_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/refresh_series.md)
- [search_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/search_series.md)
- [rename_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/rename_series.md)
- [add_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/add_series.md)
- [update_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/update_series.md)
- [backup](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/radarr/backup.md)
