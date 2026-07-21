# mylar-mcparr tools

Tools exposed by the mylar-mcparr server, bridging Mylar3.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `MYLAR_MODE=read-only`, only query tools are advertised:

``` shell,script(name="mylar-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | MYLAR_MODE=read-only MYLAR_URL=http://mylar:8090 MYLAR_API_KEY=x mylar-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="mylar-tools-read-only",stream=stdout)
list_comics — List all comics monitored by the Mylar3 instance.
get_comic (id) — Fetch details for a single comic in Mylar3. — required: id
list_issues (id) — List all issues for a comic in Mylar3. — required: id
list_wanted — List comics currently marked as wanted in Mylar3.
history — List download history from the Mylar3 instance.
logs — Fetch recent log entries from the Mylar3 instance.
search (name) — Search Comic Vine for a comic by name in Mylar3. — required: name
```

## Media-management mode

With `MYLAR_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="mylar-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | MYLAR_MODE=media-management MYLAR_URL=http://mylar:8090 MYLAR_API_KEY=x mylar-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="mylar-tools-media-management",stream=stdout)
list_comics — List all comics monitored by the Mylar3 instance.
get_comic (id) — Fetch details for a single comic in Mylar3. — required: id
list_issues (id) — List all issues for a comic in Mylar3. — required: id
list_wanted — List comics currently marked as wanted in Mylar3.
history — List download history from the Mylar3 instance.
logs — Fetch recent log entries from the Mylar3 instance.
search (name) — Search Comic Vine for a comic by name in Mylar3. — required: name
add_comic (id) — Add a comic to Mylar3 by ComicVine ID. — required: id
queue_comic (id) — Queue a comic for download in Mylar3. — required: id
search_wanted — Force a search for all wanted comics in Mylar3.
refresh_comic (id) — Refresh (reload) a comic in Mylar3. — required: id
```

## Full mode

With the default `MYLAR_MODE=full`, every tool is advertised:

``` shell,script(name="mylar-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | MYLAR_URL=http://mylar:8090 MYLAR_API_KEY=x mylar-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="mylar-tools-full",stream=stdout)
list_comics — List all comics monitored by the Mylar3 instance.
get_comic (id) — Fetch details for a single comic in Mylar3. — required: id
list_issues (id) — List all issues for a comic in Mylar3. — required: id
list_wanted — List comics currently marked as wanted in Mylar3.
history — List download history from the Mylar3 instance.
logs — Fetch recent log entries from the Mylar3 instance.
search (name) — Search Comic Vine for a comic by name in Mylar3. — required: name
add_comic (id) — Add a comic to Mylar3 by ComicVine ID. — required: id
queue_comic (id) — Queue a comic for download in Mylar3. — required: id
search_wanted — Force a search for all wanted comics in Mylar3.
refresh_comic (id) — Refresh (reload) a comic in Mylar3. — required: id
```

## Task documents

- [list_comics](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/list_comics.md)
- [get_comic](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/get_comic.md)
- [list_issues](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/list_issues.md)
- [list_wanted](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/list_wanted.md)
- [history](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/history.md)
- [logs](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/logs.md)
- [search](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/search.md)
- [add_comic](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/add_comic.md)
- [queue_comic](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/queue_comic.md)
- [search_wanted](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/search_wanted.md)
- [refresh_comic](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/mylar/refresh_comic.md)
