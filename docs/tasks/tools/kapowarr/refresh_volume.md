# refresh_volume

`refresh_volume` trigger a refresh-and-scan task for a volume in kapowarr. It takes a required `id` argument.

## What it returns

Start a mock Kapowarr upstream:

```shell,background(name="kapowarr-mock",ready_when="port:19512",timeout_secs=15)
mcparr-dev-mock-server --port 19512 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="kapowarr-refresh-volume",expected_exit_code=0)
KAPOWARR_URL=http://127.0.0.1:19512 KAPOWARR_API_KEY=test-key \
    kapowarr-mcparr call refresh_volume --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="kapowarr-refresh-volume",stream=stdout)
{
  "status": "queued",
  "task_id": 1
}
```
