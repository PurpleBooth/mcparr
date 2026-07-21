# wanted_missing

`wanted_missing` fetch wanted/missing episodes that have not been downloaded.

## What it returns

Start a mock Sonarr upstream:

```shell,background(name="sonarr-mock",ready_when="port:19416",timeout_secs=15)
mcparr-dev-mock-server --port 19416 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sonarr-wanted-missing",expected_exit_code=0)
SONARR_URL=http://127.0.0.1:19416 SONARR_API_KEY=test-key \
    sonarr-mcparr call wanted_missing
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sonarr-wanted-missing",stream=stdout)
{
  "records": []
}
```
