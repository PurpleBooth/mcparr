# kapowarr-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="kapowarr-missing-config",expected_exit_code=2)
kapowarr-mcparr
```

``` shell,verify(script_name="kapowarr-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: kapowarr-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="kapowarr-schemeless-url",expected_exit_code=1)
kapowarr-mcparr --url kapowarr:5656 --api-key x
```

``` shell,verify(script_name="kapowarr-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Kapowarr: upstream URL is not valid HTTP(S): kapowarr:5656
  help: set KAPOWARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="kapowarr-ftp-url",expected_exit_code=1)
kapowarr-mcparr --url ftp://kapowarr --api-key x
```

``` shell,verify(script_name="kapowarr-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Kapowarr: upstream URL is not valid HTTP(S): ftp://kapowarr
  help: set KAPOWARR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="kapowarr-blank-credential",expected_exit_code=1)
kapowarr-mcparr --url http://kapowarr:5656 --api-key ""
```

``` shell,verify(script_name="kapowarr-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Kapowarr: upstream API key is empty
  help: set KAPOWARR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="kapowarr-env-only-valid",expected_exit_code=1)
KAPOWARR_URL=http://kapowarr:5656 KAPOWARR_API_KEY=x kapowarr-mcparr
```

``` shell,verify(script_name="kapowarr-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="kapowarr-flag-overrides-env",expected_exit_code=1)
KAPOWARR_API_KEY=x kapowarr-mcparr --url http://kapowarr:5656 --api-key ""
```

``` shell,verify(script_name="kapowarr-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Kapowarr: upstream API key is empty
  help: set KAPOWARR_API_KEY (or pass --api-key) to a non-blank value

```

