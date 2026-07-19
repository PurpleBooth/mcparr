# qbittorrent-mcparr errors

The binary validates the upstream connection settings before starting and reports problems as miette diagnostics.

## Missing configuration

Running without a URL or credentials fails argument parsing:

``` shell,script(name="qbittorrent-missing-config",expected_exit_code=2)
qbittorrent-mcparr
```

``` shell,verify(script_name="qbittorrent-missing-config",stream=stderr)
error: the following required arguments were not provided:
  --url <URL>

Usage: qbittorrent-mcparr --url <URL>

For more information, try '--help'.
```

## Invalid upstream URL

A URL without an HTTP(S) scheme is rejected, naming the environment variable to fix:

``` shell,script(name="qbittorrent-schemeless-url",expected_exit_code=1)
qbittorrent-mcparr --url qbittorrent:8080 --username x --password y
```

``` shell,verify(script_name="qbittorrent-schemeless-url",stream=stderr)
Error: mcparr::config::invalid_url

  × qBittorrent: upstream URL is not valid HTTP(S): qbittorrent:8080
  help: set QBITTORRENT_URL (or pass --url) to a value beginning with http://
        or https://

```

A non-HTTP scheme is rejected the same way:

``` shell,script(name="qbittorrent-ftp-url",expected_exit_code=1)
qbittorrent-mcparr --url ftp://qbittorrent --username x --password y
```

``` shell,verify(script_name="qbittorrent-ftp-url",stream=stderr)
Error: mcparr::config::invalid_url

  × qBittorrent: upstream URL is not valid HTTP(S): ftp://qbittorrent
  help: set QBITTORRENT_URL (or pass --url) to a value beginning with http://
        or https://

```

## Blank credentials

Blank credentials are rejected, naming the environment variable to fix:

``` shell,script(name="qbittorrent-blank-credential",expected_exit_code=1)
qbittorrent-mcparr --url http://qbittorrent:8080 --username "" --password y
```

``` shell,verify(script_name="qbittorrent-blank-credential",stream=stderr)
Error: mcparr::config::missing_api_key

  × qBittorrent: upstream API key is empty
  help: set QBITTORRENT_USERNAME (or pass --api-key) to a non-blank value

```

## Environment variables

Environment variables work the same as flags. With a valid URL and
credentials in the environment, the binary starts and waits for the MCP
initialize handshake on stdin; with stdin closed it exits with a
transport error:

``` shell,script(name="qbittorrent-env-only-valid",expected_exit_code=1)
QBITTORRENT_URL=http://qbittorrent:8080 QBITTORRENT_USERNAME=x QBITTORRENT_PASSWORD=y qbittorrent-mcparr
```

``` shell,verify(script_name="qbittorrent-env-only-valid",stream=stderr)
Error: mcparr::transport::server

  × MCP server error: connection closed: initialize request
  help: check the server logs for details on the initialization failure

```

A flag overrides the environment variable, so a blank flag value is
rejected even when the environment variable is set:

``` shell,script(name="qbittorrent-flag-overrides-env",expected_exit_code=1)
QBITTORRENT_USERNAME=x qbittorrent-mcparr --url http://qbittorrent:8080 --username "" --password y
```

``` shell,verify(script_name="qbittorrent-flag-overrides-env",stream=stderr)
Error: mcparr::config::missing_api_key

  × qBittorrent: upstream API key is empty
  help: set QBITTORRENT_USERNAME (or pass --api-key) to a non-blank value

```

