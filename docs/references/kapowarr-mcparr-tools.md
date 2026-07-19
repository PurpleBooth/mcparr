# kapowarr-mcparr tools

Tools exposed by the kapowarr-mcparr server, bridging Kapowarr.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `KAPOWARR_MODE=read-only`, only query tools are advertised:

``` shell,script(name="kapowarr-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | KAPOWARR_MODE=read-only KAPOWARR_URL=http://kapowarr:5656 KAPOWARR_API_KEY=x kapowarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="kapowarr-tools-read-only",stream=stdout)
list_volumes — List all comic volumes in the Kapowarr library.
search_volumes (query) — Search the Kapowarr volume library by query. — required: query
get_volume (id) — Fetch details for a single volume in Kapowarr. — required: id
volume_stats — Fetch volume statistics from the Kapowarr library.
get_issue (id) — Fetch details for a single issue in Kapowarr. — required: id
search_cv (query) — Search Comic Vine for volumes by query in Kapowarr. — required: query
list_credentials — List stored credentials (service accounts) in Kapowarr.
list_tasks — List scheduled and running tasks in Kapowarr.
task_history — Fetch task history from Kapowarr.
task_planning — Fetch task scheduling/planning info from Kapowarr.
about — Fetch system about info from Kapowarr.
root_folders — List configured root folders in Kapowarr.
activity_queue — Fetch the activity/download queue from Kapowarr.
activity_history — Fetch activity/download history from Kapowarr.
blocklist — List the blocklist in Kapowarr.
```

## Media-management mode

With `KAPOWARR_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="kapowarr-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | KAPOWARR_MODE=media-management KAPOWARR_URL=http://kapowarr:5656 KAPOWARR_API_KEY=x kapowarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="kapowarr-tools-media-management",stream=stdout)
list_volumes — List all comic volumes in the Kapowarr library.
search_volumes (query) — Search the Kapowarr volume library by query. — required: query
get_volume (id) — Fetch details for a single volume in Kapowarr. — required: id
volume_stats — Fetch volume statistics from the Kapowarr library.
get_issue (id) — Fetch details for a single issue in Kapowarr. — required: id
search_cv (query) — Search Comic Vine for volumes by query in Kapowarr. — required: query
check_auth — Verify the Kapowarr API key is valid.
list_credentials — List stored credentials (service accounts) in Kapowarr.
list_tasks — List scheduled and running tasks in Kapowarr.
task_history — Fetch task history from Kapowarr.
task_planning — Fetch task scheduling/planning info from Kapowarr.
about — Fetch system about info from Kapowarr.
root_folders — List configured root folders in Kapowarr.
activity_queue — Fetch the activity/download queue from Kapowarr.
activity_history — Fetch activity/download history from Kapowarr.
blocklist — List the blocklist in Kapowarr.
add_volume (comicvine_id) — Add a volume to Kapowarr by ComicVine ID and root folder. — required: comicvine_id
delete_volume (id) — Delete a volume from Kapowarr by its ID. — required: id
refresh_volume (id) — Trigger a refresh-and-scan task for a volume in Kapowarr. — required: id
search_volume (id) — Trigger an auto-search task for a volume in Kapowarr. — required: id
regenerate_api_key — Regenerate the Kapowarr API key.
```

## Full mode

With the default `KAPOWARR_MODE=full`, every tool is advertised:

``` shell,script(name="kapowarr-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | KAPOWARR_URL=http://kapowarr:5656 KAPOWARR_API_KEY=x kapowarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="kapowarr-tools-full",stream=stdout)
list_volumes — List all comic volumes in the Kapowarr library.
search_volumes (query) — Search the Kapowarr volume library by query. — required: query
get_volume (id) — Fetch details for a single volume in Kapowarr. — required: id
volume_stats — Fetch volume statistics from the Kapowarr library.
get_issue (id) — Fetch details for a single issue in Kapowarr. — required: id
search_cv (query) — Search Comic Vine for volumes by query in Kapowarr. — required: query
check_auth — Verify the Kapowarr API key is valid.
list_credentials — List stored credentials (service accounts) in Kapowarr.
list_tasks — List scheduled and running tasks in Kapowarr.
task_history — Fetch task history from Kapowarr.
task_planning — Fetch task scheduling/planning info from Kapowarr.
about — Fetch system about info from Kapowarr.
root_folders — List configured root folders in Kapowarr.
activity_queue — Fetch the activity/download queue from Kapowarr.
activity_history — Fetch activity/download history from Kapowarr.
blocklist — List the blocklist in Kapowarr.
add_volume (comicvine_id) — Add a volume to Kapowarr by ComicVine ID and root folder. — required: comicvine_id
delete_volume (id) — Delete a volume from Kapowarr by its ID. — required: id
refresh_volume (id) — Trigger a refresh-and-scan task for a volume in Kapowarr. — required: id
search_volume (id) — Trigger an auto-search task for a volume in Kapowarr. — required: id
regenerate_api_key — Regenerate the Kapowarr API key.
```

