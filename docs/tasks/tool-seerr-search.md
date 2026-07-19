# search

> Task: search for media (movies, TV shows) by term on a `Seerr` instance.

The `search` tool calls `GET /api/v1/search?query=TERM` on the upstream and
returns the search results as `JSON` text content. The `query` argument is
required.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="seerr-search-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SEERR_URL=http://seerr:5055 SEERR_API_KEY=*** seerr-mcparr \
    | grep -q 'search'
```

## Calling the tool returns search results

The `tools/call` request invokes the tool with a `query` argument and returns
matching media as `JSON` text content. The response includes `"content"` and
the tool name in the result.

```shell,script(name="seerr-call-search")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"search","arguments":{"query":"Dune"}}}\n' \
    | SEERR_URL=http://seerr:5055 SEERR_API_KEY=*** seerr-mcparr \
    | grep -q '"content"'
```
