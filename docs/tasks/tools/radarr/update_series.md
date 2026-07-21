# update_series

`update_series` update an existing series. pass the full series json object. It takes a required `id` argument.

## What it returns

Start a mock Radarr upstream:

```shell,background(name="radarr-mock",ready_when="port:19432",timeout_secs=15)
mcparr-dev-mock-server --port 19432 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="radarr-update-series",expected_exit_code=0)
RADARR_URL=http://127.0.0.1:19432 RADARR_API_KEY=test-key \
    radarr-mcparr call update_series --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="radarr-update-series",stream=stdout)
{}
```
