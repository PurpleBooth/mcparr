# whisparr-mcparr tools

Tools exposed by the whisparr-mcparr server, bridging Whisparr (Servarr family).

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `WHISPARR_MODE=read-only`, only query tools are advertised:

``` shell,script(name="whisparr-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | WHISPARR_MODE=read-only WHISPARR_URL=http://whisparr:6969 WHISPARR_API_KEY=x whisparr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="whisparr-tools-read-only",stream=stdout)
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

With `WHISPARR_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="whisparr-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | WHISPARR_MODE=media-management WHISPARR_URL=http://whisparr:6969 WHISPARR_API_KEY=x whisparr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="whisparr-tools-media-management",stream=stdout)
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

With the default `WHISPARR_MODE=full`, every tool is advertised:

``` shell,script(name="whisparr-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | WHISPARR_URL=http://whisparr:6969 WHISPARR_API_KEY=x whisparr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="whisparr-tools-full",stream=stdout)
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

- [list_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/list_series.md)
- [system_status](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/system_status.md)
- [episodes](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/episodes.md)
- [episode_files](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/episode_files.md)
- [history](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/history.md)
- [calendar](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/calendar.md)
- [wanted_missing](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/wanted_missing.md)
- [queue](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/queue.md)
- [logs](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/logs.md)
- [quality_profiles](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/quality_profiles.md)
- [tags](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/tags.md)
- [notifications](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/notifications.md)
- [health](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/health.md)
- [disk_space](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/disk_space.md)
- [commands](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/commands.md)
- [metadata](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/metadata.md)
- [import_lists](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/import_lists.md)
- [manual_imports](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/manual_imports.md)
- [blocklist](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/blocklist.md)
- [root_folders](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/root_folders.md)
- [backups](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/backups.md)
- [search](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/search.md)
- [get_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/get_series.md)
- [delete_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/delete_series.md)
- [refresh_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/refresh_series.md)
- [search_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/search_series.md)
- [rename_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/rename_series.md)
- [add_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/add_series.md)
- [update_series](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/update_series.md)
- [backup](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/whisparr/backup.md)
