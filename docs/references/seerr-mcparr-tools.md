# seerr-mcparr tools

Tools exposed by the seerr-mcparr server, bridging Seerr.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `SEERR_MODE=read-only`, only query tools are advertised:

``` shell,script(name="seerr-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SEERR_MODE=read-only SEERR_URL=http://seerr:5055 SEERR_API_KEY=x seerr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="seerr-tools-read-only",stream=stdout)
status — Fetch server status (version, app name) from the Overseerr/Seerr instance.
requests — List all media requests.
request_count — Fetch request counts (pending, approved, etc.).
discover_movies — Discover movies.
discover_tv — Discover TV shows.
discover_trending — Discover trending media.
media — List all media known to the instance.
users — List all users.
main_settings — Fetch main settings.
search (query) — Search for media by term. — required: query
get_movie (movieId) — Fetch details for a single movie by its TMDB ID. — required: movieId
get_tv (tvId) — Fetch details for a single TV show by its TMDB ID. — required: tvId
get_person (personId) — Fetch details for a person by their TMDB ID. — required: personId
```

## Media-management mode

With `SEERR_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="seerr-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SEERR_MODE=media-management SEERR_URL=http://seerr:5055 SEERR_API_KEY=x seerr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="seerr-tools-media-management",stream=stdout)
status — Fetch server status (version, app name) from the Overseerr/Seerr instance.
requests — List all media requests.
request_count — Fetch request counts (pending, approved, etc.).
discover_movies — Discover movies.
discover_tv — Discover TV shows.
discover_trending — Discover trending media.
media — List all media known to the instance.
users — List all users.
main_settings — Fetch main settings.
search (query) — Search for media by term. — required: query
get_movie (movieId) — Fetch details for a single movie by its TMDB ID. — required: movieId
get_tv (tvId) — Fetch details for a single TV show by its TMDB ID. — required: tvId
get_person (personId) — Fetch details for a person by their TMDB ID. — required: personId
delete_request (requestId) — Delete a media request by its request ID. — required: requestId
retry_request (requestId) — Retry a failed media request by its request ID. — required: requestId
submit_request (mediaType) — Submit a new media request. Requires mediaType ('movie' or 'tv') and mediaId (TMDB ID). — required: mediaType
```

## Full mode

With the default `SEERR_MODE=full`, every tool is advertised:

``` shell,script(name="seerr-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SEERR_URL=http://seerr:5055 SEERR_API_KEY=x seerr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="seerr-tools-full",stream=stdout)
status — Fetch server status (version, app name) from the Overseerr/Seerr instance.
requests — List all media requests.
request_count — Fetch request counts (pending, approved, etc.).
discover_movies — Discover movies.
discover_tv — Discover TV shows.
discover_trending — Discover trending media.
media — List all media known to the instance.
users — List all users.
main_settings — Fetch main settings.
search (query) — Search for media by term. — required: query
get_movie (movieId) — Fetch details for a single movie by its TMDB ID. — required: movieId
get_tv (tvId) — Fetch details for a single TV show by its TMDB ID. — required: tvId
get_person (personId) — Fetch details for a person by their TMDB ID. — required: personId
delete_request (requestId) — Delete a media request by its request ID. — required: requestId
retry_request (requestId) — Retry a failed media request by its request ID. — required: requestId
submit_request (mediaType) — Submit a new media request. Requires mediaType ('movie' or 'tv') and mediaId (TMDB ID). — required: mediaType
regenerate_api_key — Regenerate the API key.
```

## Task documents

- [status](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/status.md)
- [requests](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/requests.md)
- [request_count](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/request_count.md)
- [discover_movies](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/discover_movies.md)
- [discover_tv](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/discover_tv.md)
- [discover_trending](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/discover_trending.md)
- [media](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/media.md)
- [users](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/users.md)
- [main_settings](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/main_settings.md)
- [search](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/search.md)
- [get_movie](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/get_movie.md)
- [get_tv](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/get_tv.md)
- [get_person](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/get_person.md)
- [delete_request](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/delete_request.md)
- [retry_request](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/retry_request.md)
- [submit_request](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/submit_request.md)
- [regenerate_api_key](https://codeberg.org/PurpleBooth/mcparr/src/branch/main/docs/tasks/tools/seerr/regenerate_api_key.md)
