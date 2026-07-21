# system_status

`system_status` fetch system status (version, app name) from the servarr-family instance.

## What it returns

Start a mock Lidarr upstream:

```shell,background(name="lidarr-mock",ready_when="port:19400",timeout_secs=15)
mcparr-dev-mock-server --port 19400 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="lidarr-system-status",expected_exit_code=0)
LIDARR_URL=http://127.0.0.1:19400 LIDARR_API_KEY=test-key \
    lidarr-mcparr call system_status
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="lidarr-system-status",stream=stdout)
{
  "version": "4.0.0.0",
  "appName": "Sonarr",
  "appData": "/config",
  "isWindows": false
}
```
