# list_books

> Task: list all books in the `LazyLibrarian` database.

The `list_books` tool calls `GET /api?apikey=<key>&cmd=getAllBooks` on the
upstream `LazyLibrarian` instance and returns the book list as `JSON` text
content.

## Build

```shell,script(name="build")
cargo build
```

## The tool is advertised in `tools/list`

```shell,script(name="lazylibrarian-list-books-tool")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=*** target/debug/lazylibrarian-mcparr \
    | grep -q 'list_books'
```

## Calling the tool returns book data

```shell,script(name="lazylibrarian-call-list-books")
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_books","arguments":{}}}\n' \
    | LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=*** target/debug/lazylibrarian-mcparr \
    | grep -q '"content"'
```
