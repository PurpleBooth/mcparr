# list_episodes

`list_episodes` list episodes with subtitles for a given series in bazarr. It takes a required `seriesid` argument.

## What it returns

Start a mock Bazarr upstream:

```shell,background(name="bazarr-mock",ready_when="port:19496",timeout_secs=15)
mcparr-dev-mock-server --port 19496 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="bazarr-list-episodes",expected_exit_code=0)
BAZARR_URL=http://127.0.0.1:19496 BAZARR_API_KEY=test-key \
    bazarr-mcparr call list_episodes --arg seriesid=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="bazarr-list-episodes",stream=stdout)
[
  {
    "episodeNumber": 1,
    "id": 1,
    "seriesId": 42
  }
]
```
