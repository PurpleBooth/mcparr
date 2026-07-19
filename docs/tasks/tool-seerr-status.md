# status

> Task: fetch server status (version, app name) from a `Seerr` instance.

The `status` tool calls `GET /api/v1/status` on the upstream and returns the
status object as `JSON` text content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="seerr-status-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SEERR_URL=http://seerr:5055 SEERR_API_KEY=*** seerr-mcparr \
    | grep -q 'status'
```

## Calling the tool returns status data

```shell,script(name="seerr-call-status")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"status","arguments":{}}}\n' \
    | SEERR_URL=http://seerr:5055 SEERR_API_KEY=*** seerr-mcparr \
    | grep -q '"content"'
```
