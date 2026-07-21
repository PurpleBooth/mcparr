# get_series

`get_series` fetch a single series by its internal id. It takes a required `id` argument.

## What it returns

Start a mock Radarr upstream:

```shell,background(name="radarr-mock",ready_when="port:19432",timeout_secs=15)
mcparr-dev-mock-server --port 19432 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="radarr-get-series",expected_exit_code=0)
RADARR_URL=http://127.0.0.1:19432 RADARR_API_KEY=test-key \
    radarr-mcparr call get_series --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="radarr-get-series",stream=stdout)
{
  "genres": [
    "Drama"
  ],
  "id": 1,
  "imdbId": "tt1234567",
  "monitored": true,
  "network": "ABC",
  "overview": "A test show",
  "path": "/tv/test-show",
  "qualityProfileId": 1,
  "seasons": [
    {
      "monitored": true,
      "seasonNumber": 1,
      "statistics": {
        "episodeCount": 10,
        "episodeFileCount": 8,
        "percentOfEpisodes": 80.0
      }
    }
  ],
  "sortTitle": "test show",
  "status": "continuing",
  "title": "Test Show",
  "tvdbId": 12345,
  "year": 2023
}
```
