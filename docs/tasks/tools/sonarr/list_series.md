# list_series

`list_series` list all monitored series from the servarr-family instance.

## What it returns

Start a mock Sonarr upstream:

```shell,background(name="sonarr-mock",ready_when="port:19416",timeout_secs=15)
mcparr-dev-mock-server --port 19416 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sonarr-list-series",expected_exit_code=0)
SONARR_URL=http://127.0.0.1:19416 SONARR_API_KEY=test-key \
    sonarr-mcparr call list_series
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sonarr-list-series",stream=stdout)
[
  {
    "id": 1,
    "title": "Test Show",
    "sortTitle": "test show",
    "status": "continuing",
    "monitored": true,
    "year": 2023,
    "tvdbId": 12345,
    "imdbId": "tt1234567",
    "overview": "A test show",
    "genres": [
      "Drama"
    ],
    "path": "/tv/test-show",
    "qualityProfileId": 1
  }
]
```
