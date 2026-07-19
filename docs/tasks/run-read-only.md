# Access modes

> Task: choose what the `MCP` server is allowed to do to the upstream service.

Three access modes control which tools the server will dispatch:

| Mode               | Query tools | Media-management tools | Settings tools |
|--------------------|:-----------:|:----------------------:|:--------------:|
| `read-only`        | yes         | no                     | no             |
| `media-management` | yes         | yes                    | no             |
| `full`             | yes         | yes                    | yes            |

- **Query** — list series, check system status, view the download queue.
- **Media management** — add/remove series, trigger searches, manage downloads.
- **Settings** — change application configuration, restart, manage credentials.

## Build

```shell,script(name="build")
cargo build
```

## Select a mode

Pass `--mode` on the command line:

```text,skip()
target/debug/sonarr-mcparr --url http://sonarr:8989 --api-key your-key --mode media-management
```

Or set the environment variable:

```text,skip()
SONARR_MODE=media-management
```

## Verify the flag appears in `--help`

```shell,script(name="mode-flag")
target/debug/sonarr-mcparr --help | grep -q -- '--mode'
```

## Read-only mode

The most restrictive mode. Only query tools are dispatched — the `LLM` can ask
"What series do I have?" or "Is the download queue empty?" but cannot add,
remove, or change anything.

```text,skip()
target/debug/sonarr-mcparr --url http://sonarr:8989 --api-key your-key --mode read-only
```

## Media-management mode

The recommended mode for day-to-day use. The `LLM` can add series, check
download status, and manage media — but cannot change application settings,
restart the service, or rotate `API` keys.

```text,skip()
target/debug/sonarr-mcparr --url http://sonarr:8989 --api-key your-key --mode media-management
```

## Full access mode

The default. All tools are available, including settings changes. Use this only
when you trust the `LLM` or are running locally.

```text,skip()
target/debug/sonarr-mcparr --url http://sonarr:8989 --api-key your-key --mode full
```

## What happens when a blocked tool is called

The server returns a tool-level error visible to the `LLM`:

```text,skip()
server is in MediaManagement mode and tool 'restart_service' is categorized as Settings
```

The tool handler is never invoked, so no request reaches the upstream.

## Composing with other modes

Access mode composes with `OIDC` auth, `OAuth2` upstream auth, and the
transport selection. All are independent:

```text,skip()
SONARR_MODE=media-management
SONARR_JWKS_URL=https://idp.example.com/jwks
SONARR_JWT_ISSUER=https://idp.example.com
SONARR_JWT_AUDIENCE=mcparr-sonarr
SONARR_TRANSPORT=https
SONARR_TLS_CERT=/certs/sonarr.pem
SONARR_TLS_KEY=/certs/sonarr-key.pem
```
