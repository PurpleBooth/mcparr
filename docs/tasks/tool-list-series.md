# list_series

> Task: list all monitored series from a `Servarr`-family instance (`Sonarr`,
> `Radarr`, `Lidarr`, `LazyLibrarian`, `Prowlarr`).

The `list_series` tool calls `GET /api/v3/series` on the upstream and returns
the series list as `JSON` text content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="sonarr-list-series-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SONARR_URL=http://sonarr:8989 SONARR_API_KEY=*** target/debug/sonarr-mcparr \
    | grep -q 'list_series'
```

```shell,script(name="lidarr-list-series-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | LIDARR_URL=http://lidarr:8686 LIDARR_API_KEY=*** target/debug/lidarr-mcparr \
    | grep -q 'list_series'
```

```shell,script(name="radarr-list-series-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | RADARR_URL=http://radarr:7878 RADARR_API_KEY=*** target/debug/radarr-mcparr \
    | grep -q 'list_series'
```

```shell,script(name="prowlarr-list-series-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | PROWLARR_URL=http://prowlarr:9696 PROWLARR_API_KEY=*** target/debug/prowlarr-mcparr \
    | grep -q 'list_series'
```

## Calling the tool returns series data

The `tools/call` request invokes the tool and returns the upstream's series
list as `JSON` text content. The response includes `"content"` and the tool
name in the result.

```shell,script(name="sonarr-call-list-series")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_series","arguments":{}}}\n' \
    | SONARR_URL=http://sonarr:8989 SONARR_API_KEY=*** target/debug/sonarr-mcparr \
    | grep -q '"content"'
```
