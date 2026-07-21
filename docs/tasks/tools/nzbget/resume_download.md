# resume_download

`resume_download` resume all downloads in nzbget.

## What it returns

Start a mock NZBGet upstream:

```shell,background(name="nzbget-mock",ready_when="port:19560",timeout_secs=15)
mcparr-dev-mock-server --port 19560 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="nzbget-resume-download",expected_exit_code=0)
NZBGET_URL=http://127.0.0.1:19560/jsonrpc NZBGET_USERNAME=nzbget NZBGET_PASSWORD=test-key \
    nzbget-mcparr call resume_download
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="nzbget-resume-download",stream=stdout)
"resumed"
```
