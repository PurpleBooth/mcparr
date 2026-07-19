# overseerr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="overseerr-missing-config",expected_exit_code=2)
overseerr-mcparr
```

``` shell,verify(script_name="overseerr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: overseerr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="overseerr-schemeless-url",expected_exit_code=1)
overseerr-mcparr --url overseerr:5055 --api-key x
```

``` shell,verify(script_name="overseerr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Overseerr: upstream URL is not valid HTTP(S): overseerr:5055
  help: set OVERSEERR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="overseerr-ftp-url",expected_exit_code=1)
overseerr-mcparr --url ftp://overseerr --api-key x
```

``` shell,verify(script_name="overseerr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Overseerr: upstream URL is not valid HTTP(S): ftp://overseerr
  help: set OVERSEERR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="overseerr-blank-credential",expected_exit_code=1)
overseerr-mcparr --url http://overseerr:5055 --api-key ""
```

``` shell,verify(script_name="overseerr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Overseerr: upstream API key is empty
  help: set OVERSEERR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="overseerr-env-only-valid",expected_exit_code=1)
OVERSEERR_URL=http://overseerr:5055 OVERSEERR_API_KEY=x overseerr-mcparr
```

``` shell,verify(script_name="overseerr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="overseerr-flag-overrides-env",expected_exit_code=1)
OVERSEERR_API_KEY=x overseerr-mcparr --url http://overseerr:5055 --api-key ""
```

``` shell,verify(script_name="overseerr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Overseerr: upstream API key is empty
  help: set OVERSEERR_API_KEY (or pass --api-key) to a non-blank value

```

