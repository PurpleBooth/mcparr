# prowlarr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="prowlarr-missing-config",expected_exit_code=2)
prowlarr-mcparr
```

``` shell,verify(script_name="prowlarr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: prowlarr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="prowlarr-schemeless-url",expected_exit_code=1)
prowlarr-mcparr --url prowlarr:9696 --api-key x
```

``` shell,verify(script_name="prowlarr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Prowlarr: upstream URL is not valid HTTP(S): prowlarr:9696
  help: set PROWLARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="prowlarr-ftp-url",expected_exit_code=1)
prowlarr-mcparr --url ftp://prowlarr --api-key x
```

``` shell,verify(script_name="prowlarr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Prowlarr: upstream URL is not valid HTTP(S): ftp://prowlarr
  help: set PROWLARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="prowlarr-blank-credential",expected_exit_code=1)
prowlarr-mcparr --url http://prowlarr:9696 --api-key ""
```

``` shell,verify(script_name="prowlarr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Prowlarr: upstream API key is empty
  help: set PROWLARR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="prowlarr-env-only-valid",expected_exit_code=1)
PROWLARR_URL=http://prowlarr:9696 PROWLARR_API_KEY=x prowlarr-mcparr
```

``` shell,verify(script_name="prowlarr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="prowlarr-flag-overrides-env",expected_exit_code=1)
PROWLARR_API_KEY=x prowlarr-mcparr --url http://prowlarr:9696 --api-key ""
```

``` shell,verify(script_name="prowlarr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Prowlarr: upstream API key is empty
  help: set PROWLARR_API_KEY (or pass --api-key) to a non-blank value

```

