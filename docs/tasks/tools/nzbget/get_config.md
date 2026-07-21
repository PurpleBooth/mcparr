# get_config

`get_config` fetch the nzbget configuration values.

## What it returns

Start a mock NZBGet upstream:

```shell,background(name="nzbget-mock",ready_when="port:19560",timeout_secs=15)
mcparr-dev-mock-server --port 19560 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="nzbget-get-config",expected_exit_code=0)
NZBGET_URL=http://127.0.0.1:19560/jsonrpc NZBGET_USERNAME=nzbget NZBGET_PASSWORD=test-key \
    nzbget-mcparr call get_config
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="nzbget-get-config",stream=stdout)
[
  {
    "Name": "MainDir",
    "Value": "/downloads"
  }
]
```
