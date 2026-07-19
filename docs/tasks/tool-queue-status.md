# queue_status

> Task: fetch the download queue from a `SABnzbd` instance.

The `queue_status` tool calls `GET /api?mode=queue&output=json` on the upstream
`SABnzbd` instance and returns the queue as `JSON` text content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="sabnzbd-queue-status-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SABNZBD_URL=http://sabnzbd:8080 SABNZBD_API_KEY=*** target/debug/sabnzbd-mcparr \
    | grep -q 'queue_status'
```

## Calling the tool returns queue data

```shell,script(name="sabnzbd-call-queue-status")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"queue_status","arguments":{}}}\n' \
    | SABNZBD_URL=http://sabnzbd:8080 SABNZBD_API_KEY=*** target/debug/sabnzbd-mcparr \
    | grep -q '"content"'
```
