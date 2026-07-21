# quality_profiles

`quality_profiles` fetch quality profiles.

## What it returns

Start a mock Readarr upstream:

```shell,background(name="readarr-mock",ready_when="port:19448",timeout_secs=15)
mcparr-dev-mock-server --port 19448 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="readarr-quality-profiles",expected_exit_code=0)
READARR_URL=http://127.0.0.1:19448 READARR_API_KEY=test-key \
    readarr-mcparr call quality_profiles
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="readarr-quality-profiles",stream=stdout)
[]
```
