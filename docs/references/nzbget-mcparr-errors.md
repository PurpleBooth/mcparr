# nzbget-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="nzbget-missing-config",expected_exit_code=2)
nzbget-mcparr
```

``` shell,verify(script_name="nzbget-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: nzbget-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="nzbget-schemeless-url",expected_exit_code=1)
nzbget-mcparr --url nzbget:6789 --username x --password y
```

``` shell,verify(script_name="nzbget-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × NZBGet: upstream URL is not valid HTTP(S): nzbget:6789
  help: set NZBGET_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="nzbget-ftp-url",expected_exit_code=1)
nzbget-mcparr --url ftp://nzbget --username x --password y
```

``` shell,verify(script_name="nzbget-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × NZBGet: upstream URL is not valid HTTP(S): ftp://nzbget
  help: set NZBGET_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="nzbget-blank-credential",expected_exit_code=1)
nzbget-mcparr --url http://nzbget:6789 --username "" --password y
```

``` shell,verify(script_name="nzbget-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × NZBGet: upstream API key is empty
  help: set NZBGET_USERNAME (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="nzbget-env-only-valid",expected_exit_code=1)
NZBGET_URL=http://nzbget:6789 NZBGET_USERNAME=x NZBGET_PASSWORD=y nzbget-mcparr
```

``` shell,verify(script_name="nzbget-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="nzbget-flag-overrides-env",expected_exit_code=1)
NZBGET_USERNAME=x nzbget-mcparr --url http://nzbget:6789 --username "" --password y
```

``` shell,verify(script_name="nzbget-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × NZBGet: upstream API key is empty
  help: set NZBGET_USERNAME (or pass --api-key) to a non-blank value

```

