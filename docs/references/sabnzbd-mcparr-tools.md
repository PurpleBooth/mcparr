# sabnzbd-mcparr tools

Tools exposed by the sabnzbd-mcparr server, bridging SABnzbd.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `SABNZBD_MODE=read-only`, only query tools are advertised:

``` shell,script(name="sabnzbd-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SABNZBD_MODE=read-only SABNZBD_URL=http://sabnzbd:8080 SABNZBD_API_KEY=x sabnzbd-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="sabnzbd-tools-read-only",stream=stdout)
queue_status — Fetch the current download queue from the SABnzbd instance.
get_history — Fetch the download history from the SABnzbd instance.
get_server_stats — Fetch per-server download statistics from SABnzbd.
get_full_status — Fetch the full status object (speed, disk space, queue summary) from SABnzbd.
get_version — Fetch the SABnzbd version string.
get_config — Fetch the SABnzbd configuration tree.
```

## Media-management mode

With `SABNZBD_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="sabnzbd-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SABNZBD_MODE=media-management SABNZBD_URL=http://sabnzbd:8080 SABNZBD_API_KEY=x sabnzbd-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="sabnzbd-tools-media-management",stream=stdout)
queue_status — Fetch the current download queue from the SABnzbd instance.
add_nzb (url) — Add an NZB download by its URL. — required: url
pause_queue — Pause the entire SABnzbd download queue.
resume_queue — Resume the SABnzbd download queue after it has been paused.
get_history — Fetch the download history from the SABnzbd instance.
get_server_stats — Fetch per-server download statistics from SABnzbd.
get_full_status — Fetch the full status object (speed, disk space, queue summary) from SABnzbd.
get_version — Fetch the SABnzbd version string.
get_config — Fetch the SABnzbd configuration tree.
delete_job (nzo_id) — Delete a job from the SABnzbd download queue. — required: nzo_id
retry_job (nzo_id) — Retry a failed job in SABnzbd. — required: nzo_id
set_speed_limit (limit) — Set the SABnzbd download speed limit. — required: limit
toggle_pause (nzo_id) — Pause a single job in the SABnzbd queue. — required: nzo_id
change_complete_action (action) — Change the post-complete action for a job in the SABnzbd queue. — required: action
purge_queue — Purge the entire SABnzbd download queue, removing all jobs.
restart_repair — Restart SABnzbd and trigger a queue repair.
shutdown_restart — Restart the SABnzbd service.
```

## Full mode

With the default `SABNZBD_MODE=full`, every tool is advertised:

``` shell,script(name="sabnzbd-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SABNZBD_URL=http://sabnzbd:8080 SABNZBD_API_KEY=x sabnzbd-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="sabnzbd-tools-full",stream=stdout)
queue_status — Fetch the current download queue from the SABnzbd instance.
add_nzb (url) — Add an NZB download by its URL. — required: url
pause_queue — Pause the entire SABnzbd download queue.
resume_queue — Resume the SABnzbd download queue after it has been paused.
get_history — Fetch the download history from the SABnzbd instance.
get_server_stats — Fetch per-server download statistics from SABnzbd.
get_full_status — Fetch the full status object (speed, disk space, queue summary) from SABnzbd.
get_version — Fetch the SABnzbd version string.
get_config — Fetch the SABnzbd configuration tree.
delete_job (nzo_id) — Delete a job from the SABnzbd download queue. — required: nzo_id
retry_job (nzo_id) — Retry a failed job in SABnzbd. — required: nzo_id
set_speed_limit (limit) — Set the SABnzbd download speed limit. — required: limit
toggle_pause (nzo_id) — Pause a single job in the SABnzbd queue. — required: nzo_id
change_complete_action (action) — Change the post-complete action for a job in the SABnzbd queue. — required: action
purge_queue — Purge the entire SABnzbd download queue, removing all jobs.
restart_repair — Restart SABnzbd and trigger a queue repair.
shutdown_restart — Restart the SABnzbd service.
```

## Task documents

- [queue_status](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/queue_status.md)
- [add_nzb](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/add_nzb.md)
- [pause_queue](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/pause_queue.md)
- [resume_queue](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/resume_queue.md)
- [get_history](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/get_history.md)
- [get_server_stats](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/get_server_stats.md)
- [get_full_status](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/get_full_status.md)
- [get_version](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/get_version.md)
- [get_config](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/get_config.md)
- [delete_job](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/delete_job.md)
- [retry_job](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/retry_job.md)
- [set_speed_limit](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/set_speed_limit.md)
- [toggle_pause](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/toggle_pause.md)
- [change_complete_action](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/change_complete_action.md)
- [purge_queue](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/purge_queue.md)
- [restart_repair](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/restart_repair.md)
- [shutdown_restart](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/sabnzbd/shutdown_restart.md)
