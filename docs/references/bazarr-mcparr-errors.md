# bazarr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="bazarr-missing-config",expected_exit_code=2)
bazarr-mcparr
```

``` shell,verify(script_name="bazarr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: bazarr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="bazarr-schemeless-url",expected_exit_code=1)
bazarr-mcparr --url bazarr:6767 --api-key x
```

``` shell,verify(script_name="bazarr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Bazarr: upstream URL is not valid HTTP(S): bazarr:6767
  help: set BAZARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="bazarr-ftp-url",expected_exit_code=1)
bazarr-mcparr --url ftp://bazarr --api-key x
```

``` shell,verify(script_name="bazarr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Bazarr: upstream URL is not valid HTTP(S): ftp://bazarr
  help: set BAZARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="bazarr-blank-credential",expected_exit_code=1)
bazarr-mcparr --url http://bazarr:6767 --api-key ""
```

``` shell,verify(script_name="bazarr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Bazarr: upstream API key is empty
  help: set BAZARR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="bazarr-env-only-valid",expected_exit_code=1)
BAZARR_URL=http://bazarr:6767 BAZARR_API_KEY=x bazarr-mcparr
```

``` shell,verify(script_name="bazarr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="bazarr-flag-overrides-env",expected_exit_code=1)
BAZARR_API_KEY=x bazarr-mcparr --url http://bazarr:6767 --api-key ""
```

``` shell,verify(script_name="bazarr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Bazarr: upstream API key is empty
  help: set BAZARR_API_KEY (or pass --api-key) to a non-blank value

```

