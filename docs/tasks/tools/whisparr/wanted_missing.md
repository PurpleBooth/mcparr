# wanted_missing

`wanted_missing` fetch wanted/missing episodes that have not been downloaded.

## What it returns

Start a mock Whisparr upstream:

```shell,background(name="whisparr-mock",ready_when="port:19464",timeout_secs=15)
mcparr-dev-mock-server --port 19464 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="whisparr-wanted-missing",expected_exit_code=0)
WHISPARR_URL=http://127.0.0.1:19464 WHISPARR_API_KEY=test-key \
    whisparr-mcparr call wanted_missing
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="whisparr-wanted-missing",stream=stdout)
{
  "records": []
}
```
