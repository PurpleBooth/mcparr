# status

`status` fetch server status (version, app name) from the overseerr/seerr instance.

## What it returns

Start a mock Seerr upstream:

```shell,background(name="seerr-mock",ready_when="port:19592",timeout_secs=15)
mcparr-dev-mock-server --port 19592 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="seerr-status",expected_exit_code=0)
SEERR_URL=http://127.0.0.1:19592 SEERR_API_KEY=test-key \
    seerr-mcparr call status
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="seerr-status",stream=stdout)
{
  "appVersion": "v1.33",
  "version": "1.0.0"
}
```
