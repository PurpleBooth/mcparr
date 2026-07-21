# system_status

`system_status` fetch system status (version, app name) from the servarr-family instance.

## What it returns

Start a mock Prowlarr upstream:

```shell,background(name="prowlarr-mock",ready_when="port:19480",timeout_secs=15)
mcparr-dev-mock-server --port 19480 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="prowlarr-system-status",expected_exit_code=0)
PROWLARR_URL=http://127.0.0.1:19480 PROWLARR_API_KEY=test-key \
    prowlarr-mcparr call system_status
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="prowlarr-system-status",stream=stdout)
{
  "version": "4.0.0.0",
  "appName": "Sonarr",
  "appData": "/config",
  "isWindows": false
}
```
