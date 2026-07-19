# lazylibrarian-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="lazylibrarian-missing-config",expected_exit_code=2)
lazylibrarian-mcparr
```

``` shell,verify(script_name="lazylibrarian-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: lazylibrarian-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="lazylibrarian-schemeless-url",expected_exit_code=1)
lazylibrarian-mcparr --url lazylibrarian:5299 --api-key x
```

``` shell,verify(script_name="lazylibrarian-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × LazyLibrarian: upstream URL is not valid HTTP(S): lazylibrarian:5299
  help: set LAZYLIBRARIAN_URL (or pass --url) to a value beginning with
        http:// or https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="lazylibrarian-ftp-url",expected_exit_code=1)
lazylibrarian-mcparr --url ftp://lazylibrarian --api-key x
```

``` shell,verify(script_name="lazylibrarian-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × LazyLibrarian: upstream URL is not valid HTTP(S): ftp://lazylibrarian
  help: set LAZYLIBRARIAN_URL (or pass --url) to a value beginning with
        http:// or https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="lazylibrarian-blank-credential",expected_exit_code=1)
lazylibrarian-mcparr --url http://lazylibrarian:5299 --api-key ""
```

``` shell,verify(script_name="lazylibrarian-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × LazyLibrarian: upstream API key is empty
  help: set LAZYLIBRARIAN_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="lazylibrarian-env-only-valid",expected_exit_code=1)
LAZYLIBRARIAN_URL=http://lazylibrarian:5299 LAZYLIBRARIAN_API_KEY=x lazylibrarian-mcparr
```

``` shell,verify(script_name="lazylibrarian-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="lazylibrarian-flag-overrides-env",expected_exit_code=1)
LAZYLIBRARIAN_API_KEY=x lazylibrarian-mcparr --url http://lazylibrarian:5299 --api-key ""
```

``` shell,verify(script_name="lazylibrarian-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × LazyLibrarian: upstream API key is empty
  help: set LAZYLIBRARIAN_API_KEY (or pass --api-key) to a non-blank value

```

