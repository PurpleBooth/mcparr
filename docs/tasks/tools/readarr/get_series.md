# get_series

`get_series` fetch a single series by its internal id. It takes a required `id` argument.

## What it returns

Start a mock Readarr upstream:

```shell,background(name="readarr-mock",ready_when="port:19448",timeout_secs=15)
mcparr-dev-mock-server --port 19448 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="readarr-get-series",expected_exit_code=0)
READARR_URL=http://127.0.0.1:19448 READARR_API_KEY=test-key \
    readarr-mcparr call get_series --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="readarr-get-series",stream=stdout)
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
