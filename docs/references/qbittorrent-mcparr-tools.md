# qbittorrent-mcparr tools

Tools exposed by the qbittorrent-mcparr server, bridging qBittorrent.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `QBITTORRENT_MODE=read-only`, only query tools are advertised:

``` shell,script(name="qbittorrent-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | QBITTORRENT_MODE=read-only QBITTORRENT_URL=http://qbittorrent:8080 QBITTORRENT_USERNAME=x QBITTORRENT_PASSWORD=y qbittorrent-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="qbittorrent-tools-read-only",stream=stdout)
list_torrents — List all torrents from the qBittorrent instance (authenticates first).
```

## Media-management mode

With `QBITTORRENT_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="qbittorrent-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | QBITTORRENT_MODE=media-management QBITTORRENT_URL=http://qbittorrent:8080 QBITTORRENT_USERNAME=x QBITTORRENT_PASSWORD=y qbittorrent-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="qbittorrent-tools-media-management",stream=stdout)
list_torrents — List all torrents from the qBittorrent instance (authenticates first).
add_torrent (url) — Add a torrent by magnet link or torrent file URL. — required: url
pause_torrent (hash) — Pause a torrent by its info hash. — required: hash
resume_torrent (hash) — Resume a paused torrent by its info hash. — required: hash
delete_torrent (hash) — Delete a torrent by its info hash. — required: hash
```

## Full mode

With the default `QBITTORRENT_MODE=full`, every tool is advertised:

``` shell,script(name="qbittorrent-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | QBITTORRENT_URL=http://qbittorrent:8080 QBITTORRENT_USERNAME=x QBITTORRENT_PASSWORD=y qbittorrent-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="qbittorrent-tools-full",stream=stdout)
list_torrents — List all torrents from the qBittorrent instance (authenticates first).
add_torrent (url) — Add a torrent by magnet link or torrent file URL. — required: url
pause_torrent (hash) — Pause a torrent by its info hash. — required: hash
resume_torrent (hash) — Resume a paused torrent by its info hash. — required: hash
delete_torrent (hash) — Delete a torrent by its info hash. — required: hash
```

## Task documents

- [list_torrents](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/qbittorrent/list_torrents.md)
- [add_torrent](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/qbittorrent/add_torrent.md)
- [pause_torrent](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/qbittorrent/pause_torrent.md)
- [resume_torrent](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/qbittorrent/resume_torrent.md)
- [delete_torrent](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/qbittorrent/delete_torrent.md)
