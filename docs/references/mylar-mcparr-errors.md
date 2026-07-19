# mylar-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="mylar-missing-config",expected_exit_code=2)
mylar-mcparr
```

``` shell,verify(script_name="mylar-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: mylar-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="mylar-schemeless-url",expected_exit_code=1)
mylar-mcparr --url mylar:8090 --api-key x
```

``` shell,verify(script_name="mylar-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Mylar3: upstream URL is not valid HTTP(S): mylar:8090
  help: set MYLAR_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="mylar-ftp-url",expected_exit_code=1)
mylar-mcparr --url ftp://mylar --api-key x
```

``` shell,verify(script_name="mylar-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × Mylar3: upstream URL is not valid HTTP(S): ftp://mylar
  help: set MYLAR_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="mylar-blank-credential",expected_exit_code=1)
mylar-mcparr --url http://mylar:8090 --api-key ""
```

``` shell,verify(script_name="mylar-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × Mylar3: upstream API key is empty
  help: set MYLAR_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="mylar-env-only-valid",expected_exit_code=1)
MYLAR_URL=http://mylar:8090 MYLAR_API_KEY=x mylar-mcparr
```

``` shell,verify(script_name="mylar-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="mylar-flag-overrides-env",expected_exit_code=1)
MYLAR_API_KEY=x mylar-mcparr --url http://mylar:8090 --api-key ""
```

``` shell,verify(script_name="mylar-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × Mylar3: upstream API key is empty
  help: set MYLAR_API_KEY (or pass --api-key) to a non-blank value

```

