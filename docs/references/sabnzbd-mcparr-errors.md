# sabnzbd-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="sabnzbd-missing-config",expected_exit_code=2)
sabnzbd-mcparr
```

``` shell,verify(script_name="sabnzbd-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: sabnzbd-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="sabnzbd-schemeless-url",expected_exit_code=1)
sabnzbd-mcparr --url sabnzbd:8080 --api-key x
```

``` shell,verify(script_name="sabnzbd-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × SABnzbd: upstream URL is not valid HTTP(S): sabnzbd:8080
  help: set SABNZBD_URL (or pass --url) to a value beginning with http:// or
        https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="sabnzbd-ftp-url",expected_exit_code=1)
sabnzbd-mcparr --url ftp://sabnzbd --api-key x
```

``` shell,verify(script_name="sabnzbd-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × SABnzbd: upstream URL is not valid HTTP(S): ftp://sabnzbd
  help: set SABNZBD_URL (or pass --url) to a value beginning with http:// or
        https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="sabnzbd-blank-credential",expected_exit_code=1)
sabnzbd-mcparr --url http://sabnzbd:8080 --api-key ""
```

``` shell,verify(script_name="sabnzbd-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × SABnzbd: upstream API key is empty
  help: set SABNZBD_API_KEY (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="sabnzbd-env-only-valid",expected_exit_code=1)
SABNZBD_URL=http://sabnzbd:8080 SABNZBD_API_KEY=x sabnzbd-mcparr
```

``` shell,verify(script_name="sabnzbd-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="sabnzbd-flag-overrides-env",expected_exit_code=1)
SABNZBD_API_KEY=x sabnzbd-mcparr --url http://sabnzbd:8080 --api-key ""
```

``` shell,verify(script_name="sabnzbd-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × SABnzbd: upstream API key is empty
  help: set SABNZBD_API_KEY (or pass --api-key) to a non-blank value

```

