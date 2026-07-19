# Serve over HTTP or HTTPS

> Task: run a `mcparr` server over `HTTP` or `HTTPS` instead of `stdio`.

By default each `mcparr` binary speaks `MCP` over `stdio`. When you need network
access — for example, running the server in a container or cluster and
connecting from a remote `MCP` client — switch to the `HTTP` or `HTTPS`
transport.

## Build

```shell,script(name="build")
cargo build
```

## `--transport` flag selects the transport

```shell,script(name="transport-flag")
target/debug/sonarr-mcparr --help | grep -q -- '--transport'
```

## `--bind` flag sets the listen address

```shell,script(name="bind-flag")
target/debug/sonarr-mcparr --help | grep -q -- '--bind'
```

## `--tls-cert` and `--tls-key` flags for HTTPS

```shell,script(name="tls-flags")
target/debug/sonarr-mcparr --help | grep -q -- '--tls-cert'
target/debug/sonarr-mcparr --help | grep -q -- '--tls-key'
```

## `--transport http` starts an HTTP server

When `--transport http` is passed, the server listens on the given `--bind`
address (default `127.0.0.1:0`) and serves the `MCP` Streamable `HTTP`
transport at `/mcp`.

## `--transport https` starts an HTTPS server

When `--transport https` is passed, the server wraps the `HTTP` transport in
`TLS` using `rustls`. Both `--tls-cert` and `--tls-key` must be provided
(pointing to `PEM`-encoded files).

## Environment variables

All transport flags are also settable via environment variables:

| Flag           | Env var                          |
|----------------|----------------------------------|
| `--transport`  | `<SERVICE>_TRANSPORT`            |
| `--bind`       | `<SERVICE>_BIND`                 |
| `--tls-cert`   | `<SERVICE>_TLS_CERT`             |
| `--tls-key`    | `<SERVICE>_TLS_KEY`              |
