# whisparr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="whisparr-missing-config",expected_exit_code=2)
whisparr-mcparr
```

``` shell,verify(script_name="whisparr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: whisparr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="whisparr-schemeless-url",expected_exit_code=1)
whisparr-mcparr --url whisparr:6969 --api-key x
```

``` shell,verify(script_name="whisparr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Whisparr: upstream URL is not valid HTTP(S): whisparr:6969
  help: set WHISPARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="whisparr-ftp-url",expected_exit_code=1)
whisparr-mcparr --url ftp://whisparr --api-key x
```

``` shell,verify(script_name="whisparr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Whisparr: upstream URL is not valid HTTP(S): ftp://whisparr
  help: set WHISPARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="whisparr-blank-credential",expected_exit_code=1)
whisparr-mcparr --url http://whisparr:6969 --api-key ""
```

``` shell,verify(script_name="whisparr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Whisparr: upstream API key is empty
  help: set WHISPARR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="whisparr-env-only-valid",expected_exit_code=1)
WHISPARR_URL=http://whisparr:6969 WHISPARR_API_KEY=x whisparr-mcparr
```

``` shell,verify(script_name="whisparr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="whisparr-flag-overrides-env",expected_exit_code=1)
WHISPARR_API_KEY=x whisparr-mcparr --url http://whisparr:6969 --api-key ""
```

``` shell,verify(script_name="whisparr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Whisparr: upstream API key is empty
  help: set WHISPARR_API_KEY (or pass --api-key) to a non-blank value

```

