# mcparr

Model Context Protocol (`MCP`) servers for the media-management stack running
in the cluster — `Sonarr`, `Radarr`, `Lidarr`, `LazyLibrarian`, `SABnzbd`,
`qBittorrent`, `Prowlarr`, `Overseerr`, `Readarr`, `Whisparr`, `Bazarr`,
`Mylar`, `Kapowarr`, and `Nzbget`. One codebase, one binary per service.

## Why does this exist?

I wanted an `MCP` server for my `*arr` stack so I could ask an `LLM` about my
media library, check download queues, and monitor torrent status — all through
a single conversational interface. I couldn't find one that ticked all the
boxes: `Rust` (not another `Python` dependency to manage), read-only by
default, contract-validated against upstream specs, and behind-the-proxy
authentication support. So I built one.

The existing landscape is mostly `Python`/`FastMCP` servers that focus on
write operations (adding media, managing torrents). `mcparr` takes the opposite
stance: it starts read-only, only queries, and blocks mutations unless
explicitly opted out of. That makes it safe to hand to an `LLM` without
worrying about it deleting your library.

## Quick start

```shell,script(name="build")
cargo build
```

Each server reads its connection settings from service-prefixed environment
variables:

```shell,script(name="run-lidarr")
LIDARR_URL=http://lidarr:8686 LIDARR_API_KEY=*** target/debug/lidarr
```

Flags override environment variables, and `--help` lists every option:

```shell,script(name="help")
target/debug/lidarr --help
```

## Services

| Binary          | Upstream         | `URL` env var             | `API` key env var             |
|-----------------|------------------|---------------------------|-------------------------------|
| `sonarr`        | `TV` manager     | `SONARR_URL`              | `SONARR_API_KEY`              |
| `radarr`        | Film manager     | `RADARR_URL`              | `RADARR_API_KEY`              |
| `lidarr`        | Music manager     | `LIDARR_URL`              | `LIDARR_API_KEY`              |
| `lazylibrarian` | Book manager     | `LAZYLIBRARIAN_URL`       | `LAZYLIBRARIAN_API_KEY`       |
| `sabnzbd`       | Usenet           | `SABNZBD_URL`             | `SABNZBD_API_KEY`             |
| `qbittorrent`   | `BitTorrent`     | `QBITTORRENT_URL`         | `QBITTORRENT_USERNAME` / `_PASSWORD` |
| `prowlarr`      | Indexer          | `PROWLARR_URL`            | `PROWLARR_API_KEY`            |
| `overseerr`     | Request mgr      | `OVERSEERR_URL`           | `OVERSEERR_API_KEY`           |
| `readarr`       | eBook mgr        | `READARR_URL`             | `READARR_API_KEY`             |
| `whisparr`      | Adult content    | `WHISPARR_URL`            | `WHISPARR_API_KEY`            |
| `bazarr`        | Subtitles        | `BAZARR_URL`              | `BAZARR_API_KEY`              |
| `mylar`         | Comics manager   | `MYLAR_URL`               | `MYLAR_API_KEY`               |
| `kapowarr`      | Comics manager   | `KAPOWARR_URL`            | `KAPOWARR_API_KEY`            |
| `nzbget`         | Usenet          | `NZBGET_URL`              | `NZBGET_API_KEY`              |

## Documentation

Tasks (activities a user might want to achieve):

- [Add a server to an MCP client](docs/tasks/add-to-client.md) — connect to
  Claude Desktop, Cursor, Cline, or any stdio `MCP` client
- [Authenticate with OIDC](docs/tasks/authenticate-oidc.md) — require `JWT`
  bearer token validation against your identity provider's `JWKS` endpoint
- [Authenticate with OAuth2](docs/tasks/authenticate-oauth2.md) — obtain a
  bearer token for upstreams behind an auth proxy
- [Access modes](docs/tasks/run-read-only.md) — choose between `read-only`,
  `media-management`, and `full` access
- [Serve over HTTP or HTTPS](docs/tasks/serve-http.md) — switch from `stdio`
  to network transport

Per-tool recipes:

- [list_series](docs/tasks/tool-list-series.md) — list monitored series from a
  `Servarr`-family instance
- [system_status](docs/tasks/tool-system-status.md) — fetch system status from a
  `Servarr`-family instance
- [list_torrents](docs/tasks/tool-list-torrents.md) — list torrents from
  `qBittorrent`
- [queue_status](docs/tasks/tool-queue-status.md) — fetch the download queue
  from `SABnzbd`
- [status](docs/tasks/tool-overseerr-status.md) — fetch server status from an
  `Overseerr` / `Seerr` instance
- [search](docs/tasks/tool-overseerr-search.md) — search for media by term on an
  `Overseerr` / `Seerr` instance
- [list_books](docs/tasks/tool-lazylibrarian-books.md) — list all books from
  `LazyLibrarian`
- [list_authors](docs/tasks/tool-lazylibrarian-authors.md) — list all authors
  from `LazyLibrarian`

Reference (tables of options, flags, types, and contracts):

- [Tool reference](docs/references/tools.md) — every `MCP` tool, its category,
  arguments, and response shape, grouped by service family
- [Binaries and configuration](docs/references/binaries.md) — every binary, its
  `CLI` flags, and environment variables
- [Error reference](docs/references/errors.md) — how config errors are reported
  with `miette` diagnostics
- [Troubleshooting](docs/references/troubleshooting.md) — every error condition,
  its cause, and how to fix it
- [Alternatives](docs/references/alternatives.md) — other approaches to
  bridging media services to `MCP`, and why this project chose its design

## Architecture

For a deep dive into the project's intention, component diagram, and design
principles, see the [architecture documentation](docs/architecture.md).

## License

This project is released into the public domain via the
[Unlicense](./LICENSE).
