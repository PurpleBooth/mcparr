# mcparr

Model Context Protocol (`MCP`) servers for the media-management stack running
in the cluster — `Sonarr`, `Radarr`, `Lidarr`, `LazyLibrarian`, `SABnzbd`,
`qBittorrent`, `Prowlarr`, `Seerr`, `Overseerr`, `Readarr`, `Whisparr`, `Bazarr`,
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
LIDARR_URL=http://lidarr:8686 LIDARR_API_KEY=*** target/debug/lidarr-mcparr
```

Flags override environment variables, and `--help` lists every option:

```shell,script(name="help")
target/debug/lidarr-mcparr --help
```

## Services

| Binary          | Upstream         | `URL` env var             | `API` key env var             |
|-----------------|------------------|---------------------------|-------------------------------|
| `sonarr-mcparr`        | `TV` manager     | `SONARR_URL`              | `SONARR_API_KEY`              |
| `radarr-mcparr`        | Film manager     | `RADARR_URL`              | `RADARR_API_KEY`              |
| `lidarr-mcparr`        | Music manager     | `LIDARR_URL`              | `LIDARR_API_KEY`              |
| `lazylibrarian-mcparr` | Book manager     | `LAZYLIBRARIAN_URL`       | `LAZYLIBRARIAN_API_KEY`       |
| `sabnzbd-mcparr`       | Usenet           | `SABNZBD_URL`             | `SABNZBD_API_KEY`             |
| `qbittorrent-mcparr`   | `BitTorrent`     | `QBITTORRENT_URL`         | `QBITTORRENT_USERNAME` / `_PASSWORD` |
| `prowlarr-mcparr`      | Indexer          | `PROWLARR_URL`            | `PROWLARR_API_KEY`            |
| `overseerr-mcparr`     | Request mgr      | `OVERSEERR_URL`           | `OVERSEERR_API_KEY`           |
| `seerr-mcparr`         | Request mgr      | `SEERR_URL`               | `SEERR_API_KEY`               |
| `readarr-mcparr`       | eBook mgr        | `READARR_URL`             | `READARR_API_KEY`             |
| `whisparr-mcparr`      | Adult content    | `WHISPARR_URL`            | `WHISPARR_API_KEY`            |
| `bazarr-mcparr`        | Subtitles        | `BAZARR_URL`              | `BAZARR_API_KEY`              |
| `mylar-mcparr`         | Comics manager   | `MYLAR_URL`               | `MYLAR_API_KEY`               |
| `kapowarr-mcparr`      | Comics manager   | `KAPOWARR_URL`            | `KAPOWARR_API_KEY`            |
| `nzbget-mcparr`         | Usenet          | `NZBGET_URL`              | `NZBGET_API_KEY`              |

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
- [status](docs/tasks/tool-seerr-status.md) — fetch server status from a
  `Seerr` instance
- [search](docs/tasks/tool-seerr-search.md) — search for media by term on a
  `Seerr` instance
- [list_books](docs/tasks/tool-lazylibrarian-books.md) — list all books from
  `LazyLibrarian`
- [list_authors](docs/tasks/tool-lazylibrarian-authors.md) — list all authors
  from `LazyLibrarian`

Reference (tables of options, flags, types, and contracts):

- Tool references — the tools each binary exposes, verified against the
  binary's own `tools/list` response:
  [bazarr](docs/references/bazarr-mcparr-tools.md),
  [kapowarr](docs/references/kapowarr-mcparr-tools.md),
  [lazylibrarian](docs/references/lazylibrarian-mcparr-tools.md),
  [lidarr](docs/references/lidarr-mcparr-tools.md),
  [mylar](docs/references/mylar-mcparr-tools.md),
  [nzbget](docs/references/nzbget-mcparr-tools.md),
  [overseerr](docs/references/overseerr-mcparr-tools.md),
  [prowlarr](docs/references/prowlarr-mcparr-tools.md),
  [qbittorrent](docs/references/qbittorrent-mcparr-tools.md),
  [radarr](docs/references/radarr-mcparr-tools.md),
  [readarr](docs/references/readarr-mcparr-tools.md),
  [sabnzbd](docs/references/sabnzbd-mcparr-tools.md),
  [seerr](docs/references/seerr-mcparr-tools.md),
  [sonarr](docs/references/sonarr-mcparr-tools.md),
  [whisparr](docs/references/whisparr-mcparr-tools.md)
- Binary references — per-binary usage, flags, and environment variables:
  [bazarr](docs/references/bazarr-mcparr-binary.md),
  [kapowarr](docs/references/kapowarr-mcparr-binary.md),
  [lazylibrarian](docs/references/lazylibrarian-mcparr-binary.md),
  [lidarr](docs/references/lidarr-mcparr-binary.md),
  [mylar](docs/references/mylar-mcparr-binary.md),
  [nzbget](docs/references/nzbget-mcparr-binary.md),
  [overseerr](docs/references/overseerr-mcparr-binary.md),
  [prowlarr](docs/references/prowlarr-mcparr-binary.md),
  [qbittorrent](docs/references/qbittorrent-mcparr-binary.md),
  [radarr](docs/references/radarr-mcparr-binary.md),
  [readarr](docs/references/readarr-mcparr-binary.md),
  [sabnzbd](docs/references/sabnzbd-mcparr-binary.md),
  [seerr](docs/references/seerr-mcparr-binary.md),
  [sonarr](docs/references/sonarr-mcparr-binary.md),
  [whisparr](docs/references/whisparr-mcparr-binary.md)
- Error references — how each binary reports config errors with `miette`
  diagnostics:
  [bazarr](docs/references/bazarr-mcparr-errors.md),
  [kapowarr](docs/references/kapowarr-mcparr-errors.md),
  [lazylibrarian](docs/references/lazylibrarian-mcparr-errors.md),
  [lidarr](docs/references/lidarr-mcparr-errors.md),
  [mylar](docs/references/mylar-mcparr-errors.md),
  [nzbget](docs/references/nzbget-mcparr-errors.md),
  [overseerr](docs/references/overseerr-mcparr-errors.md),
  [prowlarr](docs/references/prowlarr-mcparr-errors.md),
  [qbittorrent](docs/references/qbittorrent-mcparr-errors.md),
  [radarr](docs/references/radarr-mcparr-errors.md),
  [readarr](docs/references/readarr-mcparr-errors.md),
  [sabnzbd](docs/references/sabnzbd-mcparr-errors.md),
  [seerr](docs/references/seerr-mcparr-errors.md),
  [sonarr](docs/references/sonarr-mcparr-errors.md),
  [whisparr](docs/references/whisparr-mcparr-errors.md)
- [Troubleshooting](docs/references/troubleshooting.md) — every error condition,
  its cause, and how to fix it

## Architecture

For a deep dive into the project's intention, component diagram, and design
principles, see the [architecture documentation](docs/architecture.md).

## License

This project is released into the public domain via the
[Unlicense](./LICENSE).
