# Binaries and configuration

> Reference: the fourteen `mcparr` binaries, their `CLI` flags, and environment
> variables.

## Build

```shell,script(name="build")
cargo build
```

## The fourteen binaries

```shell,script(name="binaries-exist")
for svc in bazarr kapowarr lazylibrarian lidarr mylar nzbget overseerr prowlarr qbittorrent radarr readarr sabnzbd sonarr whisparr; do
    test -x "target/debug/$svc"
done
```

## Services

| Binary          | Upstream         | `URL` env var             | `API` key env var             |
|-----------------|------------------|---------------------------|-------------------------------|
| `bazarr`        | Subtitles        | `BAZARR_URL`              | `BAZARR_API_KEY`              |
| `kapowarr`      | Comics manager   | `KAPOWARR_URL`            | `KAPOWARR_API_KEY`            |
| `lazylibrarian` | Book manager     | `LAZYLIBRARIAN_URL`       | `LAZYLIBRARIAN_API_KEY`       |
| `lidarr`        | Music manager    | `LIDARR_URL`              | `LIDARR_API_KEY`              |
| `mylar`         | Comics manager   | `MYLAR_URL`               | `MYLAR_API_KEY`               |
| `nzbget`         | Usenet          | `NZBGET_URL`              | `NZBGET_API_KEY`              |
| `overseerr`     | Request mgr      | `OVERSEERR_URL`           | `OVERSEERR_API_KEY`           |
| `prowlarr`      | Indexer          | `PROWLARR_URL`            | `PROWLARR_API_KEY`            |
| `qbittorrent`   | `BitTorrent`     | `QBITTORRENT_URL`         | `QBITTORRENT_USERNAME` / `_PASSWORD` |
| `radarr`        | Film manager     | `RADARR_URL`              | `RADARR_API_KEY`              |
| `readarr`       | eBook mgr        | `READARR_URL`             | `READARR_API_KEY`             |
| `sabnzbd`       | Usenet           | `SABNZBD_URL`             | `SABNZBD_API_KEY`             |
| `sonarr`        | `TV` manager     | `SONARR_URL`              | `SONARR_API_KEY`              |
| `whisparr`      | Adult content    | `WHISPARR_URL`            | `WHISPARR_API_KEY`            |

## Per-service flags and environment variables

Each binary accepts the same set of flags, prefixed with the service name in
the environment variable form.

### Connection

| Flag             | Env var                          | Purpose                                      |
|------------------|----------------------------------|----------------------------------------------|
| `--url`          | `<SERVICE>_URL`                  | Base `URL` of the upstream instance          |
| `--api-key`      | `<SERVICE>_API_KEY`              | `API` key for the upstream (`*arr`, `SABnzbd`) |
| `--username`     | `<SERVICE>_USERNAME`             | `qBittorrent` username                       |
| `--password`     | `<SERVICE>_PASSWORD`             | `qBittorrent` password                       |

### Mode

| Flag           | Env var                        | Default | Purpose                                    |
|----------------|--------------------------------|---------|--------------------------------------------|
| `--read-only`  | `<SERVICE>_READ_ONLY`          | `false` | Block any tool that mutates the upstream   |

### OAuth2 (upstream behind an auth proxy)

| Flag                    | Env var                               | Purpose                          |
|-------------------------|---------------------------------------|----------------------------------|
| `--oauth-token-url`     | `<SERVICE>_OAUTH_TOKEN_URL`           | Token endpoint `URL`             |
| `--oauth-client-id`     | `<SERVICE>_OAUTH_CLIENT_ID`           | `OAuth2` client ID               |
| `--oauth-client-secret` | `<SERVICE>_OAUTH_CLIENT_SECRET`       | `OAuth2` client secret           |
| `--oauth-scope`         | `<SERVICE>_OAUTH_SCOPE`               | Optional space-delimited scopes  |

### Access mode

| Flag      | Env var              | Default | Purpose                                          |
|-----------|----------------------|---------|--------------------------------------------------|
| `--mode`  | `<SERVICE>_MODE`     | `full`  | `full`, `media-management`, or `read-only`       |

`read-only` allows only query tools (list, status, queue).
`media-management` allows queries and media operations but blocks settings
changes. `full` allows all tools.

### Transport

| Flag           | Env var                  | Default  | Purpose                                            |
|----------------|--------------------------|----------|----------------------------------------------------|
| `--transport`  | `<SERVICE>_TRANSPORT`    | `stdio`  | `stdio`, `http`, or `https`                        |
| `--bind`       | `<SERVICE>_BIND`         | varies   | Listen address for `HTTP`/`HTTPS`                   |
| `--tls-cert`   | `<SERVICE>_TLS_CERT`     | —        | `PEM` certificate file for `HTTPS`                  |
| `--tls-key`    | `<SERVICE>_TLS_KEY`      | —        | `PEM` private key file for `HTTPS`                  |

### OIDC (client token validation)

| Flag              | Env var                         | Purpose                          |
|-------------------|---------------------------------|----------------------------------|
| `--jwks-url`      | `<SERVICE>_JWKS_URL`            | `JWKS` endpoint `URL`            |
| `--jwt-issuer`    | `<SERVICE>_JWT_ISSUER`          | Expected `iss` claim             |
| `--jwt-audience`  | `<SERVICE>_JWT_AUDIENCE`        | Expected `aud` claim             |

### Static-token authentication (caller → MCP server)

| Flag                  | Env var             | Purpose                                            |
|-----------------------|---------------------|----------------------------------------------------|
| `--mcp-token-header`  | `MCP_TOKEN_HEADER`  | Header name the caller must supply (e.g. `X-MCP-Token`) |
| `--mcp-token-value`   | `MCP_TOKEN_VALUE`   | Expected token value                               |

When both are set, the `initialize` handshake is rejected unless the caller
supplies the named header with the matching value. Multiple auth modes are
additive: a request succeeds if it satisfies *any* configured authenticator.

## Service-to-env-prefix mapping

```shell,script(name="env-prefixes")
for svc in bazarr kapowarr lazylibrarian lidarr mylar nzbget overseerr prowlarr qbittorrent radarr readarr sabnzbd sonarr whisparr; do
    target/debug/$svc --help | grep -q "$(echo $svc | tr '[:lower:]' '[:upper:]')_URL"
done
```

## Version

```shell,script(name="version")
for svc in bazarr kapowarr lazylibrarian lidarr mylar nzbget overseerr prowlarr qbittorrent radarr readarr sabnzbd sonarr whisparr; do
    target/debug/$svc --version | grep -q '0\\.1\\.0'
done
```

## Flags appear in `--help`

```shell,script(name="help-flags")
for svc in bazarr kapowarr lazylibrarian lidarr mylar nzbget overseerr prowlarr qbittorrent radarr readarr sabnzbd sonarr whisparr; do
    target/debug/$svc --help | grep -q -- --url
    target/debug/$svc --help | grep -q -- --mode
    target/debug/$svc --help | grep -q -- --jwks-url
done
```
