# system_status

> Task: fetch system status (version, app name) from a `Servarr`-family
> instance (`Sonarr`, `Radarr`, `Lidarr`, `LazyLibrarian`, `Prowlarr`).

The `system_status` tool calls `GET /api/v3/system/status` on the upstream and
returns the status object as `JSON` text content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="sonarr-system-status-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SONARR_URL=http://sonarr:8989 SONARR_API_KEY=*** target/debug/sonarr-mcparr \
    | grep -q 'system_status'
```

```shell,script(name="lidarr-system-status-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | LIDARR_URL=http://lidarr:8686 LIDARR_API_KEY=*** target/debug/lidarr-mcparr \
    | grep -q 'system_status'
```

```shell,script(name="radarr-system-status-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | RADARR_URL=http://radarr:7878 RADARR_API_KEY=*** target/debug/radarr-mcparr \
    | grep -q 'system_status'
```

```shell,script(name="prowlarr-system-status-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | PROWLARR_URL=http://prowlarr:9696 PROWLARR_API_KEY=*** target/debug/prowlarr-mcparr \
    | grep -q 'system_status'
```

## Calling the tool returns status data

```shell,script(name="sonarr-call-system-status")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"system_status","arguments":{}}}\n' \
    | SONARR_URL=http://sonarr:8989 SONARR_API_KEY=*** target/debug/sonarr-mcparr \
    | grep -q '"content"'
```
