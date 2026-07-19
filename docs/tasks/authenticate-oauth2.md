# Authenticate to an upstream behind an OAuth2 proxy

> Task: configure a `mcparr` server to obtain a bearer token so it can reach an
> upstream service sitting behind an `OAuth2` auth proxy.

When your `*arr` stack, `qBittorrent`, or `SABnzbd` is behind a reverse proxy
that requires `OAuth2` authentication (`OAuth2 Proxy`, `Authentik`, `Traefik
Forward Auth`, etc.), the `mcparr` server needs to obtain a bearer token before
it can call the upstream `API`. The `client_credentials` grant is used for this
machine-to-machine flow — no user interaction required.

## Build

```shell,script(name="build")
cargo build
```

## Configure the server

Set all three `OAuth2` flags (or their environment variable equivalents):

```text,skip()
--oauth-token-url https://auth.example.com/oauth2/token
--oauth-client-id mcparr
--oauth-client-secret your-client-secret
```

Optionally add a scope:

```text,skip()
--oauth-scope "media:read"
```

Or via environment variables (using `Sonarr` as an example):

```text,skip()
SONARR_OAUTH_TOKEN_URL=https://auth.example.com/oauth2/token
SONARR_OAUTH_CLIENT_ID=mcparr
SONARR_OAUTH_CLIENT_SECRET=your-client-secret
SONARR_OAUTH_SCOPE=media:read
```

## Verify the flags appear in `--help`

```shell,script(name="oauth-help")
target/debug/sonarr-mcparr --help | grep -q -- '--oauth-token-url'
target/debug/sonarr-mcparr --help | grep -q -- '--oauth-client-id'
target/debug/sonarr-mcparr --help | grep -q -- '--oauth-client-secret'
target/debug/sonarr-mcparr --help | grep -q -- '--oauth-scope'
```

## How it works

1. The server starts and accepts `MCP` connections as normal.
2. When a tool is called (e.g. `list_series`), the server checks its token
   cache.
3. If no cached token exists, or the cached token is about to expire, the server
   sends a `POST` to the token endpoint with `grant_type=client_credentials`,
   `client_id`, and `client_secret`.
4. The auth server returns a bearer token with an expiry.
5. The server caches the token (with a 10-second safety margin) and sends
   `Authorization: Bearer *** on the upstream request, alongside the
   service's native auth (`X-Api-Key` for `*arr`, `apikey=` for `SABnzbd`,
   `SID` cookie for `qBittorrent`).

## Composing with OIDC client auth

You can use both `OAuth2` (to authenticate to the upstream) and `OIDC` (to
authenticate the `MCP` client) at the same time. They are independent layers:

```text,skip()
# Upstream auth (server -> auth proxy -> *arr)
SONARR_OAUTH_TOKEN_URL=https://auth.example.com/oauth2/token
SONARR_OAUTH_CLIENT_ID=mcparr
SONARR_OAUTH_CLIENT_SECRET=upstream-secret

# Client auth (MCP client -> mcparr server)
SONARR_JWKS_URL=https://auth.example.com/jwks
SONARR_JWT_ISSUER=https://auth.example.com
SONARR_JWT_AUDIENCE=mcparr-sonarr
```

## What happens when the auth proxy is unreachable

See [Error reference and troubleshooting](../references/troubleshooting.md) for
the full list of `OAuth2` error conditions and how to fix them.
