# readarr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="readarr-missing-config",expected_exit_code=2)
readarr-mcparr
```

``` shell,verify(script_name="readarr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: readarr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="readarr-schemeless-url",expected_exit_code=1)
readarr-mcparr --url readarr:8787 --api-key x
```

``` shell,verify(script_name="readarr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Readarr: upstream URL is not valid HTTP(S): readarr:8787
  help: set READARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="readarr-ftp-url",expected_exit_code=1)
readarr-mcparr --url ftp://readarr --api-key x
```

``` shell,verify(script_name="readarr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Readarr: upstream URL is not valid HTTP(S): ftp://readarr
  help: set READARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="readarr-blank-credential",expected_exit_code=1)
readarr-mcparr --url http://readarr:8787 --api-key ""
```

``` shell,verify(script_name="readarr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Readarr: upstream API key is empty
  help: set READARR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="readarr-env-only-valid",expected_exit_code=1)
READARR_URL=http://readarr:8787 READARR_API_KEY=x readarr-mcparr
```

``` shell,verify(script_name="readarr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="readarr-flag-overrides-env",expected_exit_code=1)
READARR_API_KEY=x readarr-mcparr --url http://readarr:8787 --api-key ""
```

``` shell,verify(script_name="readarr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Readarr: upstream API key is empty
  help: set READARR_API_KEY (or pass --api-key) to a non-blank value

```

