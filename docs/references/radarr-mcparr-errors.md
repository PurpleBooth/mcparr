# radarr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="radarr-missing-config",expected_exit_code=2)
radarr-mcparr
```

``` shell,verify(script_name="radarr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: radarr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="radarr-schemeless-url",expected_exit_code=1)
radarr-mcparr --url radarr:7878 --api-key x
```

``` shell,verify(script_name="radarr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Radarr: upstream URL is not valid HTTP(S): radarr:7878
  help: set RADARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="radarr-ftp-url",expected_exit_code=1)
radarr-mcparr --url ftp://radarr --api-key x
```

``` shell,verify(script_name="radarr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Radarr: upstream URL is not valid HTTP(S): ftp://radarr
  help: set RADARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="radarr-blank-credential",expected_exit_code=1)
radarr-mcparr --url http://radarr:7878 --api-key ""
```

``` shell,verify(script_name="radarr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Radarr: upstream API key is empty
  help: set RADARR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="radarr-env-only-valid",expected_exit_code=1)
RADARR_URL=http://radarr:7878 RADARR_API_KEY=x radarr-mcparr
```

``` shell,verify(script_name="radarr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="radarr-flag-overrides-env",expected_exit_code=1)
RADARR_API_KEY=x radarr-mcparr --url http://radarr:7878 --api-key ""
```

``` shell,verify(script_name="radarr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Radarr: upstream API key is empty
  help: set RADARR_API_KEY (or pass --api-key) to a non-blank value

```

