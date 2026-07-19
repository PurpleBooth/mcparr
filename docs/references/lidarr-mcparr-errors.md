# lidarr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="lidarr-missing-config",expected_exit_code=2)
lidarr-mcparr
```

``` shell,verify(script_name="lidarr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: lidarr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="lidarr-schemeless-url",expected_exit_code=1)
lidarr-mcparr --url lidarr:8686 --api-key x
```

``` shell,verify(script_name="lidarr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Lidarr: upstream URL is not valid HTTP(S): lidarr:8686
  help: set LIDARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="lidarr-ftp-url",expected_exit_code=1)
lidarr-mcparr --url ftp://lidarr --api-key x
```

``` shell,verify(script_name="lidarr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Lidarr: upstream URL is not valid HTTP(S): ftp://lidarr
  help: set LIDARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="lidarr-blank-credential",expected_exit_code=1)
lidarr-mcparr --url http://lidarr:8686 --api-key ""
```

``` shell,verify(script_name="lidarr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Lidarr: upstream API key is empty
  help: set LIDARR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="lidarr-env-only-valid",expected_exit_code=1)
LIDARR_URL=http://lidarr:8686 LIDARR_API_KEY=x lidarr-mcparr
```

``` shell,verify(script_name="lidarr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="lidarr-flag-overrides-env",expected_exit_code=1)
LIDARR_API_KEY=x lidarr-mcparr --url http://lidarr:8686 --api-key ""
```

``` shell,verify(script_name="lidarr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Lidarr: upstream API key is empty
  help: set LIDARR_API_KEY (or pass --api-key) to a non-blank value

```

