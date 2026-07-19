# list_authors

> Task: list all authors tracked by the `LazyLibrarian` instance.

The `list_authors` tool calls `GET /api?apikey=<key>&cmd=getIndex` on the
upstream `LazyLibrarian` instance and returns the author list as `JSON` text
content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="lazylibrarian-list-authors-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=*** target/debug/lazylibrarian-mcparr \
    | grep -q 'list_authors'
```

## Calling the tool returns author data

```shell,script(name="lazylibrarian-call-list-authors")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_authors","arguments":{}}}\n' \
    | LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=*** target/debug/lazylibrarian-mcparr \
    | grep -q '"content"'
```
