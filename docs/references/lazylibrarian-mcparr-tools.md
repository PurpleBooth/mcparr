# lazylibrarian-mcparr tools

Tools exposed by the lazylibrarian-mcparr server, bridging LazyLibrarian.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `LAZYLIBRARIAN_MODE=read-only`, only query tools are advertised:

``` shell,script(name="lazylibrarian-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | LAZYLIBRARIAN_MODE=read-only LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=x lazylibrarian-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="lazylibrarian-tools-read-only",stream=stdout)
list_authors — List all authors tracked by the LazyLibrarian instance.
list_books — List all books in the LazyLibrarian database.
list_wanted — List books currently marked as wanted in LazyLibrarian.
list_magazines — List magazines tracked by the LazyLibrarian instance.
version — Fetch version information from the LazyLibrarian instance.
stats — Fetch database statistics from the LazyLibrarian instance.
search (term) — Search for books or authors by term in LazyLibrarian. — required: term
```

## Media-management mode

With `LAZYLIBRARIAN_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="lazylibrarian-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | LAZYLIBRARIAN_MODE=media-management LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=x lazylibrarian-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="lazylibrarian-tools-media-management",stream=stdout)
list_authors — List all authors tracked by the LazyLibrarian instance.
list_books — List all books in the LazyLibrarian database.
list_wanted — List books currently marked as wanted in LazyLibrarian.
list_magazines — List magazines tracked by the LazyLibrarian instance.
version — Fetch version information from the LazyLibrarian instance.
stats — Fetch database statistics from the LazyLibrarian instance.
search (term) — Search for books or authors by term in LazyLibrarian. — required: term
add_author (name) — Add an author to LazyLibrarian by name. — required: name
queue_book (id) — Mark a book as wanted in LazyLibrarian. — required: id
search_wanted — Force a search for all wanted books in LazyLibrarian.
refresh_author (name) — Refresh (reload) an author in LazyLibrarian. — required: name
restart — Restart the LazyLibrarian service.
```

## Full mode

With the default `LAZYLIBRARIAN_MODE=full`, every tool is advertised:

``` shell,script(name="lazylibrarian-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=x lazylibrarian-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="lazylibrarian-tools-full",stream=stdout)
list_authors — List all authors tracked by the LazyLibrarian instance.
list_books — List all books in the LazyLibrarian database.
list_wanted — List books currently marked as wanted in LazyLibrarian.
list_magazines — List magazines tracked by the LazyLibrarian instance.
version — Fetch version information from the LazyLibrarian instance.
stats — Fetch database statistics from the LazyLibrarian instance.
search (term) — Search for books or authors by term in LazyLibrarian. — required: term
add_author (name) — Add an author to LazyLibrarian by name. — required: name
queue_book (id) — Mark a book as wanted in LazyLibrarian. — required: id
search_wanted — Force a search for all wanted books in LazyLibrarian.
refresh_author (name) — Refresh (reload) an author in LazyLibrarian. — required: name
restart — Restart the LazyLibrarian service.
```

