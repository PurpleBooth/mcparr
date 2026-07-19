# Error reference

> Reference: how `mcparr` servers report errors and what each error means.

## Invalid upstream `URL` is rejected

A `URL` without an `HTTP(S)` scheme is rejected with a `miette` diagnostic
naming the relevant environment variable:

```shell,script(name="reject-schemeless", expected_exit_code=1)
target/debug/lidarr-mcparr --url lidarr:8686 --api-key x
```

```shell,script(name="reject-schemeless-help")
set +e
target/debug/lidarr-mcparr --url lidarr:8686 --api-key x 2>&1 \
    | grep 'set LIDARR_URL (or pass --url) to a value beginning with http'
```

A non-`HTTP` scheme is rejected:

```shell,script(name="reject-ftp", expected_exit_code=1)
target/debug/lidarr-mcparr --url ftp://lidarr --api-key x
```

## Valid `URL` is accepted

```shell,script(name="accept-valid")
target/debug/lidarr-mcparr --url http://lidarr:8686 --api-key x
```

## Blank `API` key is rejected

```shell,script(name="reject-empty-key", expected_exit_code=1)
target/debug/lidarr-mcparr --url http://lidarr:8686 --api-key ""
```

```shell,script(name="reject-empty-key-help")
set +e
target/debug/lidarr-mcparr --url http://lidarr:8686 --api-key "" 2>&1 \
    | grep 'set LIDARR_API_KEY (or pass --api-key) to a non-blank value'
```

## Environment variables work the same as flags

```shell,script(name="env-only-valid")
LIDARR_URL=http://lidarr:8686 LIDARR_API_KEY=x target/debug/lidarr-mcparr
```

```shell,script(name="env-only-invalid", expected_exit_code=1)
LIDARR_URL=bad LIDARR_API_KEY=x target/debug/lidarr-mcparr
```

A flag overrides the environment variable:

```shell,script(name="flag-overrides-env")
LIDARR_URL=bad LIDARR_API_KEY=x target/debug/lidarr-mcparr --url http://override:1
```
