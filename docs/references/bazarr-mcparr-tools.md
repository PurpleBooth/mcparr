# bazarr-mcparr tools

Tools exposed by the bazarr-mcparr server, bridging Bazarr.

These pages are verified against the binary itself: each script below asks
the server for its `tools/list` under one access mode and the verify block
must match it exactly, so adding, renaming, or re-documenting a tool fails
the test suite until the page is updated.

Arguments are shown in parentheses after the tool name; required arguments
are called out at the end of the line.

## Read-only mode

With `BAZARR_MODE=read-only`, only query tools are advertised:

``` shell,script(name="bazarr-tools-read-only",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | BAZARR_MODE=read-only BAZARR_URL=http://bazarr:6767 BAZARR_API_KEY=x bazarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="bazarr-tools-read-only",stream=stdout)
list_episodes (seriesid) — List episodes with subtitles for a given series in Bazarr. — required: seriesid
list_movies — List all movies with subtitles in Bazarr.
list_series — List all series in Bazarr.
wanted_episodes — List episodes with missing wanted subtitles in Bazarr.
wanted_movies — List movies with missing wanted subtitles in Bazarr.
episode_history — List episode subtitle download history in Bazarr.
movie_history — List movie subtitle download history in Bazarr.
system_status — Fetch Bazarr system status (versions, environment).
languages — List configured subtitle languages in Bazarr.
language_profiles — List language profiles in Bazarr.
providers — List subtitle provider status in Bazarr.
history_stats — Fetch subtitle download history statistics from Bazarr.
system_health — List health issues in Bazarr.
system_jobs — List scheduled and running jobs in Bazarr.
badges — Fetch badge counts (wanted episodes/movies, provider issues, health) from Bazarr.
search (query) — Search for series or movies by name in Bazarr. — required: query
system_releases — Fetch the latest Bazarr releases from GitHub.
```

## Media-management mode

With `BAZARR_MODE=media-management`, query and media-management tools are
advertised; settings tools are hidden:

``` shell,script(name="bazarr-tools-media-management",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | BAZARR_MODE=media-management BAZARR_URL=http://bazarr:6767 BAZARR_API_KEY=x bazarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="bazarr-tools-media-management",stream=stdout)
list_episodes (seriesid) — List episodes with subtitles for a given series in Bazarr. — required: seriesid
list_movies — List all movies with subtitles in Bazarr.
list_series — List all series in Bazarr.
wanted_episodes — List episodes with missing wanted subtitles in Bazarr.
wanted_movies — List movies with missing wanted subtitles in Bazarr.
episode_history — List episode subtitle download history in Bazarr.
movie_history — List movie subtitle download history in Bazarr.
system_status — Fetch Bazarr system status (versions, environment).
languages — List configured subtitle languages in Bazarr.
language_profiles — List language profiles in Bazarr.
providers — List subtitle provider status in Bazarr.
history_stats — Fetch subtitle download history statistics from Bazarr.
system_health — List health issues in Bazarr.
system_jobs — List scheduled and running jobs in Bazarr.
badges — Fetch badge counts (wanted episodes/movies, provider issues, health) from Bazarr.
search (query) — Search for series or movies by name in Bazarr. — required: query
system_releases — Fetch the latest Bazarr releases from GitHub.
download_episode_subtitle (seriesid) — Search and download a subtitle for a specific episode in Bazarr. — required: seriesid
download_movie_subtitle (radarrid) — Search and download a subtitle for a specific movie in Bazarr. — required: radarrid
delete_episode_subtitle (seriesid) — Delete a subtitle file for a specific episode in Bazarr. — required: seriesid
delete_movie_subtitle (radarrid) — Delete a subtitle file for a specific movie in Bazarr. — required: radarrid
series_action (seriesid) — Run an action on a series in Bazarr (scan-disk, search-missing, search-wanted, sync). — required: seriesid
movie_action (radarrid) — Run an action on a movie in Bazarr (scan-disk, search-missing, search-wanted, sync). — required: radarrid
reset_providers — Reset all throttled subtitle providers in Bazarr.
```

## Full mode

With the default `BAZARR_MODE=full`, every tool is advertised:

``` shell,script(name="bazarr-tools-full",expected_exit_code=0)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"docs","version":"0.1.0"}}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | BAZARR_URL=http://bazarr:6767 BAZARR_API_KEY=x bazarr-mcparr \
    | mcparr-dev-list-tools
```

``` shell,verify(script_name="bazarr-tools-full",stream=stdout)
list_episodes (seriesid) — List episodes with subtitles for a given series in Bazarr. — required: seriesid
list_movies — List all movies with subtitles in Bazarr.
list_series — List all series in Bazarr.
wanted_episodes — List episodes with missing wanted subtitles in Bazarr.
wanted_movies — List movies with missing wanted subtitles in Bazarr.
episode_history — List episode subtitle download history in Bazarr.
movie_history — List movie subtitle download history in Bazarr.
system_status — Fetch Bazarr system status (versions, environment).
languages — List configured subtitle languages in Bazarr.
language_profiles — List language profiles in Bazarr.
providers — List subtitle provider status in Bazarr.
history_stats — Fetch subtitle download history statistics from Bazarr.
system_health — List health issues in Bazarr.
system_jobs — List scheduled and running jobs in Bazarr.
badges — Fetch badge counts (wanted episodes/movies, provider issues, health) from Bazarr.
search (query) — Search for series or movies by name in Bazarr. — required: query
system_releases — Fetch the latest Bazarr releases from GitHub.
download_episode_subtitle (seriesid) — Search and download a subtitle for a specific episode in Bazarr. — required: seriesid
download_movie_subtitle (radarrid) — Search and download a subtitle for a specific movie in Bazarr. — required: radarrid
delete_episode_subtitle (seriesid) — Delete a subtitle file for a specific episode in Bazarr. — required: seriesid
delete_movie_subtitle (radarrid) — Delete a subtitle file for a specific movie in Bazarr. — required: radarrid
series_action (seriesid) — Run an action on a series in Bazarr (scan-disk, search-missing, search-wanted, sync). — required: seriesid
movie_action (radarrid) — Run an action on a movie in Bazarr (scan-disk, search-missing, search-wanted, sync). — required: radarrid
reset_providers — Reset all throttled subtitle providers in Bazarr.
```

