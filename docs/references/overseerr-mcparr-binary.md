# overseerr-mcparr

MCP server bridging a running Overseerr or Seerr (media request manager) instance to MCP tool calls.

Generic usage

``` shell,script(name="overseerr-help",expected_exit_code=0)
overseerr-mcparr --help
```

``` shell,verify(script_name="overseerr-help",stream=stdout)
Media request manager

Usage: overseerr-mcparr [OPTIONS] --url <URL> [COMMAND]

Commands:
  serve  Run the MCP server over the selected transport (default)
  list   List the tools available under the current access mode
  call   Invoke a single tool by name and print its result
  help   Print this message or the help of the given subcommand(s)

Options:
      --url <URL>
          Base URL of the upstream instance
          
          [env: OVERSEERR_URL=]

      --api-key <API_KEY>
          `API` key for the upstream instance.
          
          Only used for services configured with [`AuthType::ApiKey`].
          
          [env: OVERSEERR_API_KEY=]

      --mode <MODE>
          Access mode: `full` (default), `media-management`, or `read-only`.
          
          `read-only` allows only query tools. `media-management` allows queries
          and media operations but blocks settings changes. `full` allows all
          tools including settings.
          
          [env: OVERSEERR_MODE=]
          [default: full]

      --oauth-token-url <OAUTH_TOKEN_URL>
          `OAuth2` token endpoint URL for upstreams behind an auth proxy
          
          [env: OVERSEERR_OAUTH_TOKEN_URL=]

      --oauth-client-id <OAUTH_CLIENT_ID>
          `OAuth2` client ID
          
          [env: OVERSEERR_OAUTH_CLIENT_ID=]

      --oauth-client-secret <OAUTH_CLIENT_SECRET>
          `OAuth2` client secret
          
          [env: OVERSEERR_OAUTH_CLIENT_SECRET=]

      --oauth-scope <OAUTH_SCOPE>
          Optional space-delimited `OAuth2` scope string
          
          [env: OVERSEERR_OAUTH_SCOPE=]

      --jwks-url <JWKS_URL>
          `OIDC` `JWKS` endpoint URL for client token validation
          
          [env: OVERSEERR_JWKS_URL=]

      --jwt-issuer <JWT_ISSUER>
          Expected `JWT` issuer (`iss` claim)
          
          [env: OVERSEERR_JWT_ISSUER=]

      --jwt-audience <JWT_AUDIENCE>
          Expected `JWT` audience (`aud` claim)
          
          [env: OVERSEERR_JWT_AUDIENCE=]

      --transport <TRANSPORT>
          Transport: `stdio` (default), `http`, or `https`
          
          [env: OVERSEERR_TRANSPORT=]
          [default: stdio]

      --bind <BIND>
          Bind address for `HTTP`/`HTTPS` transport (e.g. `127.0.0.1:3000`)
          
          [env: OVERSEERR_BIND=]

      --tls-cert <TLS_CERT>
          Path to the `TLS` certificate file (`PEM`) for `HTTPS` transport
          
          [env: OVERSEERR_TLS_CERT=]

      --tls-key <TLS_KEY>
          Path to the `TLS` private key file (`PEM`) for `HTTPS` transport
          
          [env: OVERSEERR_TLS_KEY=]

      --mcp-token-header <MCP_TOKEN_HEADER>
          Static-token auth: header name the caller must supply (e.g. `X-MCP-Token`).
          
          When set, the initialize handshake is rejected unless the caller supplies this header with the matching token value.
          
          [env: OVERSEERR_MCP_TOKEN_HEADER=]

      --mcp-token-value <MCP_TOKEN_VALUE>
          Static-token auth: the expected token value.
          
          Required when `--mcp-token-header` is set.
          
          [env: OVERSEERR_MCP_TOKEN_VALUE=]

      --oauth-issuer
          Enable the built-in `OAuth2` `JWT` issuer (`HTTP`/`HTTPS` only)
          
          [env: OVERSEERR_OAUTH_ISSUER=]

      --oauth-issuer-client-id <OAUTH_ISSUER_CLIENT_ID>
          Client ID expected by the built-in `OAuth2` issuer.
          
          Required when `--oauth-issuer` is set (for `client_credentials` grant requests).
          
          [env: OVERSEERR_OAUTH_ISSUER_CLIENT_ID=]

      --oauth-issuer-client-secret <OAUTH_ISSUER_CLIENT_SECRET>
          Client secret expected by the built-in `OAuth2` issuer.
          
          Required when `--oauth-issuer` is set (for `client_credentials` grant requests).
          
          [env: OVERSEERR_OAUTH_ISSUER_CLIENT_SECRET=]

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

Version

``` shell,script(name="overseerr-version",expected_exit_code=0)
overseerr-mcparr --version
```

``` shell,verify(script_name="overseerr-version",stream=stdout)
overseerr 0.1.0
```

## Configuring

Every flag has a matching environment variable. A flag overrides the
environment variable when both are set.

| Flag | Environment variable |
|------|----------------------|
| `--url` | `OVERSEERR_URL` |
| `--api-key` | `OVERSEERR_API_KEY` |
| `--mode` | `OVERSEERR_MODE` |
| `--transport` | `OVERSEERR_TRANSPORT` |
| `--bind` | `OVERSEERR_BIND` |
| `--tls-cert` | `OVERSEERR_TLS_CERT` |
| `--tls-key` | `OVERSEERR_TLS_KEY` |
| `--oauth-token-url` | `OVERSEERR_OAUTH_TOKEN_URL` |
| `--oauth-client-id` | `OVERSEERR_OAUTH_CLIENT_ID` |
| `--oauth-client-secret` | `OVERSEERR_OAUTH_CLIENT_SECRET` |
| `--oauth-scope` | `OVERSEERR_OAUTH_SCOPE` |
| `--jwks-url` | `OVERSEERR_JWKS_URL` |
| `--jwt-issuer` | `OVERSEERR_JWT_ISSUER` |
| `--jwt-audience` | `OVERSEERR_JWT_AUDIENCE` |
| `--mcp-token-header` | `MCP_TOKEN_HEADER` |
| `--mcp-token-value` | `MCP_TOKEN_VALUE` |

