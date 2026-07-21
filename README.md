# mcparr

Model Context Protocol (MCP) servers for the media-management stack running
in the cluster — Sonarr, Radarr, Lidarr, LazyLibrarian, SABnzbd,
qBittorrent, Prowlarr, Seerr, Overseerr, Readarr, Whisparr, Bazarr,
Mylar, Kapowarr, and Nzbget.

No affiation with any of these projects.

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

| Binary          | Upstream         | URL env var             | API key env var             |
|-----------------|------------------|---------------------------|-------------------------------|
| `sonarr-mcparr`        | TV manager     | `SONARR_URL`              | `SONARR_API_KEY`              |
| `radarr-mcparr`        | Film manager     | `RADARR_URL`              | `RADARR_API_KEY`              |
| `lidarr-mcparr`        | Music manager     | `LIDARR_URL`              | `LIDARR_API_KEY`              |
| `lazylibrarian-mcparr` | Book manager     | `LAZYLIBRARIAN_URL`       | `LAZYLIBRARIAN_API_KEY`       |
| `sabnzbd-mcparr`       | Usenet           | `SABNZBD_URL`             | `SABNZBD_API_KEY`             |
| `qbittorrent-mcparr`   | BitTorrent     | `QBITTORRENT_URL`         | `QBITTORRENT_USERNAME` / `_PASSWORD` |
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

### Tutorials

- [Add a server to an MCP client](docs/tasks/add-to-client.md) — connect to
  Claude Desktop, Cursor, Cline, or any stdio MCP client
- [Authenticate with OIDC](docs/tasks/authenticate-oidc.md) — require JWT
  bearer token validation against your identity provider's JWKS endpoint
- [Authenticate with OAuth2](docs/tasks/authenticate-oauth2.md) — obtain a
  bearer token for upstreams behind an auth proxy
- [Access modes](docs/tasks/run-read-only.md) — choose between `read-only`,
  `media-management`, and `full` access
- [Serve over HTTP or HTTPS](docs/tasks/serve-http.md) — switch from stdio
  to network transport

### Tool examples

- [list_series](docs/tasks/tool-list-series.md) — list monitored series from a
  Servarr-family instance
- [system_status](docs/tasks/tool-system-status.md) — fetch system status from a
  Servarr-family instance
- [list_torrents](docs/tasks/tool-list-torrents.md) — list torrents from
  qBittorrent
- [queue_status](docs/tasks/tool-queue-status.md) — fetch the download queue
  from SABnzbd
- [status](docs/tasks/tool-overseerr-status.md) — fetch server status from an
  Overseerr / Seerr instance
- [search](docs/tasks/tool-overseerr-search.md) — search for media by term on an
  Overseerr / Seerr instance
- [status](docs/tasks/tool-seerr-status.md) — fetch server status from a
  Seerr instance
- [search](docs/tasks/tool-seerr-search.md) — search for media by term on a
  Seerr instance
- [list_books](docs/tasks/tool-lazylibrarian-books.md) — list all books from
  LazyLibrarian
- [list_authors](docs/tasks/tool-lazylibrarian-authors.md) — list all authors
  from LazyLibrarian

### References

Per-service reference pages for every mcparr server — tool catalogue, binary
usage, and error diagnostics:

- **bazarr** — [tools](docs/references/bazarr-mcparr-tools.md) · [binary](docs/references/bazarr-mcparr-binary.md) · [errors](docs/references/bazarr-mcparr-errors.md)
- **kapowarr** — [tools](docs/references/kapowarr-mcparr-tools.md) · [binary](docs/references/kapowarr-mcparr-binary.md) · [errors](docs/references/kapowarr-mcparr-errors.md)
- **lazylibrarian** — [tools](docs/references/lazylibrarian-mcparr-tools.md) · [binary](docs/references/lazylibrarian-mcparr-binary.md) · [errors](docs/references/lazylibrarian-mcparr-errors.md)
- **lidarr** — [tools](docs/references/lidarr-mcparr-tools.md) · [binary](docs/references/lidarr-mcparr-binary.md) · [errors](docs/references/lidarr-mcparr-errors.md)
- **mylar** — [tools](docs/references/mylar-mcparr-tools.md) · [binary](docs/references/mylar-mcparr-binary.md) · [errors](docs/references/mylar-mcparr-errors.md)
- **nzbget** — [tools](docs/references/nzbget-mcparr-tools.md) · [binary](docs/references/nzbget-mcparr-binary.md) · [errors](docs/references/nzbget-mcparr-errors.md)
- **overseerr** — [tools](docs/references/overseerr-mcparr-tools.md) · [binary](docs/references/overseerr-mcparr-binary.md) · [errors](docs/references/overseerr-mcparr-errors.md)
- **prowlarr** — [tools](docs/references/prowlarr-mcparr-tools.md) · [binary](docs/references/prowlarr-mcparr-binary.md) · [errors](docs/references/prowlarr-mcparr-errors.md)
- **qbittorrent** — [tools](docs/references/qbittorrent-mcparr-tools.md) · [binary](docs/references/qbittorrent-mcparr-binary.md) · [errors](docs/references/qbittorrent-mcparr-errors.md)
- **radarr** — [tools](docs/references/radarr-mcparr-tools.md) · [binary](docs/references/radarr-mcparr-binary.md) · [errors](docs/references/radarr-mcparr-errors.md)
- **readarr** — [tools](docs/references/readarr-mcparr-tools.md) · [binary](docs/references/readarr-mcparr-binary.md) · [errors](docs/references/readarr-mcparr-errors.md)
- **sabnzbd** — [tools](docs/references/sabnzbd-mcparr-tools.md) · [binary](docs/references/sabnzbd-mcparr-binary.md) · [errors](docs/references/sabnzbd-mcparr-errors.md)
- **seerr** — [tools](docs/references/seerr-mcparr-tools.md) · [binary](docs/references/seerr-mcparr-binary.md) · [errors](docs/references/seerr-mcparr-errors.md)
- **sonarr** — [tools](docs/references/sonarr-mcparr-tools.md) · [binary](docs/references/sonarr-mcparr-binary.md) · [errors](docs/references/sonarr-mcparr-errors.md)
- **whisparr** — [tools](docs/references/whisparr-mcparr-tools.md) · [binary](docs/references/whisparr-mcparr-binary.md) · [errors](docs/references/whisparr-mcparr-errors.md)
- [Troubleshooting](docs/references/troubleshooting.md) — every error condition,
  its cause, and how to fix it

## Architecture

For a deep dive into the project's intention, component diagram, and design
principles, see the [architecture documentation](docs/architecture.md).

## License

This project is released into the public domain via the
[Unlicense](./LICENSE).
