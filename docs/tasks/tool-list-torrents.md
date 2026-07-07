# list_torrents

> Task: list the current torrent queue from a `qBittorrent` instance.

The `list_torrents` tool authenticates with the upstream `qBittorrent` instance
(using the configured username and password), then calls
`GET /api/v2/torrents/info` and returns the torrent list as `JSON` text content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="qbittorrent-list-torrents-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | QBITTORRENT_URL=http://qbittorrent:8080 QBITTORRENT_USERNAME=admin QBITTORRENT_PASSWORD=*** \
    | grep -q 'list_torrents'
```

## Calling the tool returns torrent data

The `tools/call` request invokes the tool. The server logs in to `qBittorrent`
automatically, then fetches the torrent list.

```shell,script(name="qbittorrent-call-list-torrents")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_torrents","arguments":{}}}\n' \
    | QBITTORRENT_URL=http://qbittorrent:8080 QBITTORRENT_USERNAME=admin QBITTORRENT_PASSWORD=*** \
    | grep -q '"content"'
```
