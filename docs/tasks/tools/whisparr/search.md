# search

`search` search for new series by term. It takes a required `term` argument.

## What it returns

Start a mock Whisparr upstream:

```shell,background(name="whisparr-mock",ready_when="port:19464",timeout_secs=15)
mcparr-dev-mock-server --port 19464 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="whisparr-search",expected_exit_code=0)
WHISPARR_URL=http://127.0.0.1:19464 WHISPARR_API_KEY=test-key \
    whisparr-mcparr call search --arg term=test
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="whisparr-search",stream=stdout)
[]
```
