# update_series

`update_series` update an existing series. pass the full series json object. It takes a required `id` argument.

## What it returns

Start a mock Lidarr upstream:

```shell,background(name="lidarr-mock",ready_when="port:19400",timeout_secs=15)
mcparr-dev-mock-server --port 19400 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="lidarr-update-series",expected_exit_code=0)
LIDARR_URL=http://127.0.0.1:19400 LIDARR_API_KEY=test-key \
    lidarr-mcparr call update_series --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="lidarr-update-series",stream=stdout)
{}
```
