# resume_group

`resume_group` resume a single download group in nzbget by its nzbid. It takes a required `nzb_id` argument.

## What it returns

Start a mock NZBGet upstream:

```shell,background(name="nzbget-mock",ready_when="port:19560",timeout_secs=15)
mcparr-dev-mock-server --port 19560 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="nzbget-resume-group",expected_exit_code=0)
NZBGET_URL=http://127.0.0.1:19560/jsonrpc NZBGET_USERNAME=nzbget NZBGET_PASSWORD=test-key \
    nzbget-mcparr call resume_group --arg nzb_id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="nzbget-resume-group",stream=stdout)
true
```
