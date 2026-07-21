# seerr-mcparr

MCP server bridging a running Seerr (media request manager) instance to MCP tool calls. Seerr is the actively maintained successor of Overseerr; both share the same REST API.

Generic usage

``` shell,script(name="seerr-help",expected_exit_code=0)
seerr-mcparr --help
```

``` shell,verify(script_name="seerr-help",stream=stdout)
Media request manager

Usage: seerr-mcparr [OPTIONS] --url <URL> [COMMAND]

Commands:
  serve  Run the MCP server over the selected transport (default)
  list   List the tools available under the current access mode
  call   Invoke a single tool by name and print its result
  help   Print this message or the help of the given subcommand(s)

Options:
      --url <URL>
          Base URL of the upstream instance
          
          [env: SEERR_URL=]

      --api-key <API_KEY>
          `API` key for the upstream instance.
          
          Only used for services configured with [`AuthType::ApiKey`].
          
          [env: SEERR_API_KEY=]

      --mode <MODE>
          Access mode: `full` (default), `media-management`, or `read-only`.
          
          `read-only` allows only query tools. `media-management` allows queries
          and media operations but blocks settings changes. `full` allows all
          tools including settings.
          
          [env: SEERR_MODE=]
          [default: full]

      --oauth-token-url <OAUTH_TOKEN_URL>
          `OAuth2` token endpoint URL for upstreams behind an auth proxy
          
          [env: SEERR_OAUTH_TOKEN_URL=]

      --oauth-client-id <OAUTH_CLIENT_ID>
          `OAuth2` client ID
          
          [env: SEERR_OAUTH_CLIENT_ID=]

      --oauth-client-secret <OAUTH_CLIENT_SECRET>
          `OAuth2` client secret
          
          [env: SEERR_OAUTH_CLIENT_SECRET=]

      --oauth-scope <OAUTH_SCOPE>
          Optional space-delimited `OAuth2` scope string
          
          [env: SEERR_OAUTH_SCOPE=]

      --jwks-url <JWKS_URL>
          `OIDC` `JWKS` endpoint URL for client token validation
          
          [env: SEERR_JWKS_URL=]

      --jwt-issuer <JWT_ISSUER>
          Expected `JWT` issuer (`iss` claim)
          
          [env: SEERR_JWT_ISSUER=]

      --jwt-audience <JWT_AUDIENCE>
          Expected `JWT` audience (`aud` claim)
          
          [env: SEERR_JWT_AUDIENCE=]

      --transport <TRANSPORT>
          Transport: `stdio` (default), `http`, or `https`
          
          [env: SEERR_TRANSPORT=]
          [default: stdio]

      --bind <BIND>
          Bind address for `HTTP`/`HTTPS` transport (e.g. `127.0.0.1:3000`)
          
          [env: SEERR_BIND=]

      --tls-cert <TLS_CERT>
          Path to the `TLS` certificate file (`PEM`) for `HTTPS` transport
          
          [env: SEERR_TLS_CERT=]

      --tls-key <TLS_KEY>
          Path to the `TLS` private key file (`PEM`) for `HTTPS` transport
          
          [env: SEERR_TLS_KEY=]

      --mcp-token-header <MCP_TOKEN_HEADER>
          Static-token auth: header name the caller must supply (e.g. `X-MCP-Token`).
          
          When set, the initialize handshake is rejected unless the caller supplies this header with the matching token value.
          
          [env: SEERR_MCP_TOKEN_HEADER=]

      --mcp-token-value <MCP_TOKEN_VALUE>
          Static-token auth: the expected token value.
          
          Required when `--mcp-token-header` is set.
          
          [env: SEERR_MCP_TOKEN_VALUE=]

      --oauth-issuer
          Enable the built-in `OAuth2` `JWT` issuer (`HTTP`/`HTTPS` only)
          
          [env: SEERR_OAUTH_ISSUER=]

      --oauth-issuer-client-id <OAUTH_ISSUER_CLIENT_ID>
          Client ID expected by the built-in `OAuth2` issuer.
          
          Required when `--oauth-issuer` is set (for `client_credentials` grant requests).
          
          [env: SEERR_OAUTH_ISSUER_CLIENT_ID=]

      --oauth-issuer-client-secret <OAUTH_ISSUER_CLIENT_SECRET>
          Client secret expected by the built-in `OAuth2` issuer.
          
          Required when `--oauth-issuer` is set (for `client_credentials` grant requests).
          
          [env: SEERR_OAUTH_ISSUER_CLIENT_SECRET=]

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

Version

``` shell,script(name="seerr-version",expected_exit_code=0)
seerr-mcparr --version
```

``` shell,verify(script_name="seerr-version",stream=stdout)
seerr 0.1.0
```

## Configuring

Every flag has a matching environment variable. A flag overrides the
environment variable when both are set.

| Flag | Environment variable |
|------|----------------------|
| `--url` | `SEERR_URL` |
| `--api-key` | `SEERR_API_KEY` |
| `--mode` | `SEERR_MODE` |
| `--transport` | `SEERR_TRANSPORT` |
| `--bind` | `SEERR_BIND` |
| `--tls-cert` | `SEERR_TLS_CERT` |
| `--tls-key` | `SEERR_TLS_KEY` |
| `--oauth-token-url` | `SEERR_OAUTH_TOKEN_URL` |
| `--oauth-client-id` | `SEERR_OAUTH_CLIENT_ID` |
| `--oauth-client-secret` | `SEERR_OAUTH_CLIENT_SECRET` |
| `--oauth-scope` | `SEERR_OAUTH_SCOPE` |
| `--jwks-url` | `SEERR_JWKS_URL` |
| `--jwt-issuer` | `SEERR_JWT_ISSUER` |
| `--jwt-audience` | `SEERR_JWT_AUDIENCE` |
| `--mcp-token-header` | `MCP_TOKEN_HEADER` |
| `--mcp-token-value` | `MCP_TOKEN_VALUE` |

