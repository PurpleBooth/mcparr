# Authenticate with OIDC

> Task: require `MCP` clients to present a valid `JWT` bearer token, verified
> against your identity provider's `JWKS` endpoint.

When your `mcparr` server is exposed beyond a single trusted machine — for
example, running as a shared service in a cluster — you can require clients to
authenticate with an `OIDC` token. The server validates the token's signature
against the `JWKS` endpoint, checks the `iss` and `aud` claims, and rejects the
`MCP` `initialize` handshake if the token is missing, expired, or signed by an
untrusted key.

This works with any `OIDC`-compatible identity provider: `Authentik`, `Keycloak`,
`Dex`, `Authelia`, `Zitadel`, etc.

## Build

```shell,script(name="build")
cargo build
```

## Configure the server

Set all three flags (or their environment variable equivalents):

```text,skip()
--jwks-url https://idp.example.com/jwks
--jwt-issuer https://idp.example.com
--jwt-audience mcparr-sonarr
```

Or via environment variables:

```text,skip()
SONARR_JWKS_URL=https://idp.example.com/jwks
SONARR_JWT_ISSUER=https://idp.example.com
SONARR_JWT_AUDIENCE=mcparr-sonarr
```

## Verify the flags appear in `--help`

```shell,script(name="jwks-help")
target/debug/sonarr-mcparr --help | grep -q -- '--jwks-url'
target/debug/sonarr-mcparr --help | grep -q -- '--jwt-issuer'
target/debug/sonarr-mcparr --help | grep -q -- '--jwt-audience'
```

## How the client authenticates

The `MCP` client must include the bearer token in the `initialize` request's
`_meta.authorization` field:

```json,skip()
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": {
    "protocolVersion": "2024-11-05",
    "capabilities": {},
    "clientInfo": { "name": "my-client", "version": "1.0" },
    "_meta": {
      "authorization": "Bearer eyJhbGciOiJSUzI1NiIs..."
    }
  }
}
```

If the token is valid, the server completes the handshake and exposes its
tools. If the token is missing, expired, or has the wrong issuer or audience,
the server rejects the `initialize` request with an `invalid_params` error.

## What happens when authentication fails

The server rejects the handshake with a descriptive error. See
[Error reference and troubleshooting](../references/troubleshooting.md) for the
full list of `OIDC` error conditions and how to fix them.

## `stdio` transport is exempt

Authentication is only enforced on the `HTTP` and `HTTPS` transports. When the
transport is `stdio` (the default), the server skips all authenticator
configuration entirely — even if `--jwks-url`, `--jwt-issuer`, `MCP_TOKEN_HEADER`,
or any other auth-related flag/env var is set.

This is intentional and follows the `MCP` security model: `stdio` access is
controlled by the operating system (process ownership), so requiring credentials
would add no security and would risk exposing them (e.g. in process listings or
child-process environments). If you need authentication, use the `HTTP` or
`HTTPS` transport.

## Composing with read-only mode

`OIDC` auth and `--read-only` are independent. You can require both a valid
token and read-only access:

```text,skip()
SONARR_JWKS_URL=https://idp.example.com/jwks
SONARR_JWT_ISSUER=https://idp.example.com
SONARR_JWT_AUDIENCE=mcparr-sonarr
SONARR_READ_ONLY=true
```
