# seerr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="seerr-missing-config",expected_exit_code=2)
seerr-mcparr
```

``` shell,verify(script_name="seerr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: seerr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="seerr-schemeless-url",expected_exit_code=1)
seerr-mcparr --url seerr:5055 --api-key x
```

``` shell,verify(script_name="seerr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Seerr: upstream URL is not valid HTTP(S): seerr:5055
  help: set SEERR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="seerr-ftp-url",expected_exit_code=1)
seerr-mcparr --url ftp://seerr --api-key x
```

``` shell,verify(script_name="seerr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Seerr: upstream URL is not valid HTTP(S): ftp://seerr
  help: set SEERR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="seerr-blank-credential",expected_exit_code=1)
seerr-mcparr --url http://seerr:5055 --api-key ""
```

``` shell,verify(script_name="seerr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Seerr: upstream API key is empty
  help: set SEERR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="seerr-env-only-valid",expected_exit_code=1)
SEERR_URL=http://seerr:5055 SEERR_API_KEY=x seerr-mcparr
```

``` shell,verify(script_name="seerr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="seerr-flag-overrides-env",expected_exit_code=1)
SEERR_API_KEY=x seerr-mcparr --url http://seerr:5055 --api-key ""
```

``` shell,verify(script_name="seerr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Seerr: upstream API key is empty
  help: set SEERR_API_KEY (or pass --api-key) to a non-blank value

```

