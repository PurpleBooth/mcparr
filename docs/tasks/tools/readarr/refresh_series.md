# refresh_series

`refresh_series` trigger a refresh (disk scan) for a series by id. It takes a required `id` argument.

## What it returns

Start a mock Readarr upstream:

```shell,background(name="readarr-mock",ready_when="port:19448",timeout_secs=15)
mcparr-dev-mock-server --port 19448 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="readarr-refresh-series",expected_exit_code=0)
READARR_URL=http://127.0.0.1:19448 READARR_API_KEY=test-key \
    readarr-mcparr call refresh_series --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="readarr-refresh-series",stream=stdout)
{
  "id": 1,
  "name": "RefreshSeries",
  "status": "queued"
}
```
