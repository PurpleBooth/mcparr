# search_series

`search_series` trigger an episode search for a series by id. It takes a required `id` argument.

## What it returns

Start a mock Sonarr upstream:

```shell,background(name="sonarr-mock",ready_when="port:19416",timeout_secs=15)
mcparr-dev-mock-server --port 19416 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sonarr-search-series",expected_exit_code=0)
SONARR_URL=http://127.0.0.1:19416 SONARR_API_KEY=test-key \
    sonarr-mcparr call search_series --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sonarr-search-series",stream=stdout)
{
  "id": 1,
  "name": "RefreshSeries",
  "status": "queued"
}
```
