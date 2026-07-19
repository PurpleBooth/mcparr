# status

> Task: fetch server status (version, app name) from an `Overseerr` or `Seerr`
> instance.

The `status` tool calls `GET /api/v1/status` on the upstream and returns the
status object as `JSON` text content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="overseerr-status-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | OVERSEERR_URL=http://overseerr:5055 OVERSEERR_API_KEY=*** target/debug/overseerr-mcparr \
    | grep -q 'status'
```

## Calling the tool returns status data

```shell,script(name="overseerr-call-status")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"status","arguments":{}}}\n' \
    | OVERSEERR_URL=http://overseerr:5055 OVERSEERR_API_KEY=*** target/debug/overseerr-mcparr \
    | grep -q '"content"'
```
