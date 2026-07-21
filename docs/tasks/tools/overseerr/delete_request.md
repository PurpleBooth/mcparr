# delete_request

`delete_request` delete a media request by its request id. It takes a required `requestId` argument.

## What it returns

Start a mock Overseerr upstream:

```shell,background(name="overseerr-mock",ready_when="port:19576",timeout_secs=15)
mcparr-dev-mock-server --port 19576 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="overseerr-delete-request",expected_exit_code=0)
OVERSEERR_URL=http://127.0.0.1:19576 OVERSEERR_API_KEY=test-key \
    overseerr-mcparr call delete_request --arg requestId=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="overseerr-delete-request",stream=stdout)
{
  "deleted": 1
}
```
