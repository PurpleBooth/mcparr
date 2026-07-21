# nzbget-mcparr tools

Tools exposed by the nzbget-mcparr server, bridging NZBGet.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `NZBGET_MODE=read-only`, only query tools are advertised:

``` shell,script(name="nzbget-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | NZBGET_MODE=read-only NZBGET_URL=http://nzbget:6789 NZBGET_USERNAME=x NZBGET_PASSWORD=y nzbget-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="nzbget-tools-read-only",stream=stdout)
status — Fetch the NZBGet server status (speed, remaining size, free disk space).
list_groups — List active download groups from the NZBGet instance.
get_history — Fetch the download history (completed and failed) from NZBGet.
load_log — Fetch recent log entries from the NZBGet instance.
get_config — Fetch the NZBGet configuration values.
```

## Media-management mode

With `NZBGET_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="nzbget-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | NZBGET_MODE=media-management NZBGET_URL=http://nzbget:6789 NZBGET_USERNAME=x NZBGET_PASSWORD=y nzbget-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="nzbget-tools-media-management",stream=stdout)
status — Fetch the NZBGet server status (speed, remaining size, free disk space).
list_groups — List active download groups from the NZBGet instance.
get_history — Fetch the download history (completed and failed) from NZBGet.
load_log — Fetch recent log entries from the NZBGet instance.
get_config — Fetch the NZBGet configuration values.
append_nzb (content, filename) — Add an NZB file to the NZBGet download queue. — required: content, filename
pause_group (nzb_id) — Pause a single download group in NZBGet by its NZBID. — required: nzb_id
resume_group (nzb_id) — Resume a single download group in NZBGet by its NZBID. — required: nzb_id
delete_group (nzb_id) — Delete a download group from NZBGet by its NZBID. — required: nzb_id
pause_download — Pause all downloads in NZBGet.
resume_download — Resume all downloads in NZBGet.
scan — Scan the NZB directory for new NZB files.
```

## Full mode

With the default `NZBGET_MODE=full`, every tool is advertised:

``` shell,script(name="nzbget-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | NZBGET_URL=http://nzbget:6789 NZBGET_USERNAME=x NZBGET_PASSWORD=y nzbget-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="nzbget-tools-full",stream=stdout)
status — Fetch the NZBGet server status (speed, remaining size, free disk space).
list_groups — List active download groups from the NZBGet instance.
get_history — Fetch the download history (completed and failed) from NZBGet.
load_log — Fetch recent log entries from the NZBGet instance.
get_config — Fetch the NZBGet configuration values.
append_nzb (content, filename) — Add an NZB file to the NZBGet download queue. — required: content, filename
pause_group (nzb_id) — Pause a single download group in NZBGet by its NZBID. — required: nzb_id
resume_group (nzb_id) — Resume a single download group in NZBGet by its NZBID. — required: nzb_id
delete_group (nzb_id) — Delete a download group from NZBGet by its NZBID. — required: nzb_id
pause_download — Pause all downloads in NZBGet.
resume_download — Resume all downloads in NZBGet.
scan — Scan the NZB directory for new NZB files.
```

## Task documents

- [status](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/status.md)
- [list_groups](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/list_groups.md)
- [get_history](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/get_history.md)
- [load_log](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/load_log.md)
- [get_config](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/get_config.md)
- [append_nzb](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/append_nzb.md)
- [pause_group](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/pause_group.md)
- [resume_group](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/resume_group.md)
- [delete_group](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/delete_group.md)
- [pause_download](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/pause_download.md)
- [resume_download](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/resume_download.md)
- [scan](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/nzbget/scan.md)
