# manual_imports

`manual_imports` fetch manual import entries.

## What it returns

Start a mock Prowlarr upstream:

```shell,background(name="prowlarr-mock",ready_when="port:19480",timeout_secs=15)
mcparr-dev-mock-server --port 19480 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="prowlarr-manual-imports",expected_exit_code=0)
PROWLARR_URL=http://127.0.0.1:19480 PROWLARR_API_KEY=test-key \
    prowlarr-mcparr call manual_imports
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="prowlarr-manual-imports",stream=stdout)
[]
```
