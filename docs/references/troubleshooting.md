# Error reference and troubleshooting

> Reference spec: every error condition a `mcparr` server or library can raise,
> what causes it, and how to fix it.

## Build

```shell,script(name="build")
cargo build
```

## Config validation errors

These are raised before the server starts, during argument validation in
`mcparr-config`.

### Invalid upstream URL

The `--url` value (or `<SERVICE>_URL` env var) does not begin with `http://`
or `https://`.

```text,skip()
Error: mcparr::config::invalid_url

  × Sonarr: upstream URL is not valid HTTP(S): lidarr:8989
  help: set SONARR_URL (or pass --url) to a value beginning with http:// or
        https://
```

**Causes:**
- The scheme was omitted (`sonarr:8989` instead of `http://sonarr:8989`)
- The env var is set to a bare hostname
- A `tcp://` or `ftp://` scheme was used instead of `HTTP(S)`

**Fix:** set the env var or flag to a fully-qualified `HTTP(S)` URL:

```shell,skip()
export SONARR_URL=http://sonarr.media.svc.cluster.local:8989
```

### Empty API key

The `--api-key` value (or `<SERVICE>_API_KEY` env var) is blank.

```text,skip()
Error: mcparr::config::missing_api_key

  × Sonarr: upstream API key is empty
  help: set SONARR_API_KEY (or pass --api-key) to a non-blank value
```

**Causes:**
- The env var is set but empty
- The flag was passed with an empty string (`--api-key ""`)
- For `qBittorrent`, the `--username` or `--password` is blank

**Fix:** set the API key to the value shown in the upstream service's settings
page (Settings → General → Security in Sonarr/Radarr/Lidarr/Prowlarr, or
Config → General → API Key in SABnzbd).

## Runtime errors

These are raised while the server is running, when an MCP tool call fails.

### HTTP transport failure

The typed client could not reach the upstream service.

```text,skip()
Error: mcparr::client::http

  × HTTP request failed: error sending request for url (http://sonarr:8989/api/v3/series)
  help: check that the upstream URL is reachable and the host is running
```

**Causes:**
- The upstream service is down or restarting
- The `URL` points at the wrong port or hostname
- A network policy or firewall is blocking the connection
- `DNS` resolution failed (common with short service names vs. FQDN)

**Fix:**
- Verify the service is running: `kubectl get pods -n media | grep sonarr`
- Verify connectivity from the server: `curl -sf http://sonarr:8989/api/v3/system/status`
- If using `Kubernetes` service names, use the cluster-internal FQDN:
  `http://sonarr.media.svc.cluster.local:8989`
- Check `NetworkPolicy` rules if the server runs in a different namespace

### Authentication failure

The upstream service rejected the API key or credentials.

```text,skip()
Error: mcparr::client::bad_status

  × upstream returned status 401: {"message": "Unauthorized"}
  help: inspect the response body for details, and verify the API key or credentials
```

**Causes:**
- The API key was rotated and the env var wasn't updated
- The `qBittorrent` username/password changed
- The upstream service was reinstalled, generating a new API key

**Fix:**
- For `Servarr` services: Settings → General → Security → copy the API Key
- For `SABnzbd`: Config → General → API Key → copy the full key
- For `qBittorrent`: Tools → Options → Web UI → verify username and password
- Restart the MCP server with the updated credentials

### Not authenticated (qBittorrent only)

A protected endpoint was called before `login()`.

```text,skip()
Error: mcparr::client::not_authenticated

  × client is not authenticated
  help: call login() before requesting protected endpoints
```

**Causes:** this should never surface to an MCP client because
`QbittorrentTools` calls `login()` automatically before each `list_torrents`
call. If you see this error, it means the `qBittorrent` `Web API` rejected the
login and the subsequent `torrents/info` call was attempted without a session.

**Fix:** verify the `qBittorrent` username and password are correct, and that
the `Web API` is enabled under Tools → Options → Web UI.

### Read-only mode rejection

The server is running with `--read-only` and a non-read-only tool was called.

```text,skip()
CallToolResult {
  is_error: true,
  content: [Text(
    "server is in read-only mode and tool 'add_series' is not marked read-only"
  )]
}
```

**Causes:** the server was started with `--read-only` (or
`<SERVICE>_READ_ONLY=true`) and the `MCP` client attempted to call a tool that
is not annotated with `read_only_hint: true`.

**Fix:** either remove the `--read-only` flag, or only call tools that are
marked read-only in the `tools/list` response.

### OAuth2 authentication failures

When the upstream service sits behind an `OAuth2` auth proxy (e.g. `OAuth2
Proxy`, `Authentik`, `Keycloak`, `Traefik Forward Auth`), the `MCP` server can
be configured to obtain a bearer token using the `client_credentials` grant.
The `--oauth-token-url`, `--oauth-client-id`, and `--oauth-client-secret` flags
(or their `<SERVICE>_OAUTH_*` env var equivalents) must all be set together.

#### Token endpoint unreachable

```text,skip()
Error: mcparr::oauth::transport

  × OAuth2 token request failed: error sending request for url
    (https://auth.example.com/oauth2/token)
  help: check that the issuer URL is reachable and the auth service is running
```

**Causes:**
- The auth service is down or restarting
- The `--oauth-token-url` points at the wrong endpoint
- `DNS` resolution failed for the auth service hostname

**Fix:** verify the auth service is running and the token endpoint URL is
correct. Test with `curl`:

```shell,skip()
curl -sf -X POST https://auth.example.com/oauth2/token \
  -d "grant_type=client_credentials" \
  -d "client_id=$OAUTH_CLIENT_ID" \
  -d "client_secret=$OAUTH_CLIENT_SECRET"
```

#### Invalid client credentials

```text,skip()
Error: mcparr::oauth::token_endpoint

  × OAuth2 token endpoint returned status 401: {"error":"invalid_client"}
  help: verify the issuer URL, client ID, and client secret are correct
```

**Causes:**
- The client ID or secret is wrong or expired
- The client was deleted from the auth server
- The client does not have permission to use the `client_credentials` grant

**Fix:** verify the client credentials in the auth server's admin panel and
ensure the client has the `client_credentials` grant type enabled.

### OIDC / JWKS token validation failures

When the server is configured with `--jwks-url`, `--jwt-issuer`, and
`--jwt-audience`, clients must present a valid `JWT` bearer token in the
`initialize` request's `_meta.authorization` field.

#### Missing token

The client connected without providing a bearer token.

```text,skip()
Error: mcparr::auth::missing_token

  × no bearer token provided
  help: set the _meta.authorization field in the initialize request to 'Bearer <token>'
```

**Fix:** configure the `MCP` client to pass a token in the `initialize`
metadata.

#### JWKS endpoint unreachable

```text,skip()
Error: mcparr::auth::jwks_fetch

  × failed to fetch JWKS from https://idp.example.com/jwks: connection refused
  help: check that the JWKS URL is reachable and the identity provider is running
```

**Causes:** the identity provider is down, or the `--jwks-url` is wrong.

**Fix:** verify the `JWKS` endpoint with `curl`:

```shell,skip()
curl -sf https://idp.example.com/jwks | jq '.keys[0].kid'
```

#### Expired or invalid token

```text,skip()
Error: mcparr::auth::expired

  × token has expired
  help: obtain a fresh token from the identity provider
```

**Fix:** the client must obtain a fresh token from the identity provider before
connecting.

#### Issuer or audience mismatch

```text,skip()
Error: mcparr::auth::issuer_mismatch

  × token issuer mismatch: expected https://idp.example.com, got https://wrong-idp.example.com
  help: verify the --jwt-issuer flag matches your identity provider's issuer URL
```

**Fix:** ensure the `--jwt-issuer` and `--jwt-audience` flags match the values
configured in your identity provider for this `MCP` server's client.

### Schema generation failures

These occur when running `just refresh-schemas` (or `cargo run -p
mcparr-dev-schema-gen`).

#### Fetch failure

```text,skip()
Error: mcparr_dev_schema_gen::fetch

  × failed to fetch https://raw.githubusercontent.com/.../openapi.json: connection refused
  help: check network connectivity and that the URL is reachable
```

**Fix:** verify internet access and that `GitHub` is reachable from the build
host.

#### Malformed $ref

```text,skip()
Error: mcparr_dev_schema_gen::malformed_ref

  × malformed $ref: segment NewType not found in reference #/components/schemas/NewType
  help: the upstream OpenAPI spec may have changed; re-download and retry
```

**Causes:** the upstream `OpenAPI` spec was updated and references a component
that does not exist (upstream bug), or the spec was only partially downloaded.

**Fix:** re-download the spec. If the error persists, the upstream spec is
broken — file an issue against the upstream project.

## Mock server test failures

### Bind failure

```text,skip()
Error: mcparr::mock::bind

  × failed to bind mock server listener: Address already in use (os error 98)
```

**Causes:** another process is using the random port the mock tried to bind
(rare, since the mock uses `127.0.0.1:0` for OS-assigned ports).

**Fix:** re-run the tests — the OS will assign a different port.
