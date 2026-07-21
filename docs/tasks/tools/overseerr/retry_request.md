# retry_request

`retry_request` retry a failed media request by its request id. It takes a required `requestId` argument.

## What it returns

Start a mock Overseerr upstream:

```shell,background(name="overseerr-mock",ready_when="port:19576",timeout_secs=15)
mcparr-dev-mock-server --port 19576 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="overseerr-retry-request",expected_exit_code=0)
OVERSEERR_URL=http://127.0.0.1:19576 OVERSEERR_API_KEY=test-key \
    overseerr-mcparr call retry_request --arg requestId=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="overseerr-retry-request",stream=stdout)
{
  "id": 1,
  "status": "retrying"
}
```
