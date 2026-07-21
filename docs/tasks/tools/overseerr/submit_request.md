# submit_request

`submit_request` submit a new media request. requires mediatype ('movie' or 'tv') and mediaid (tmdb id). It takes a required `mediaType` argument.

## What it returns

Start a mock Overseerr upstream:

```shell,background(name="overseerr-mock",ready_when="port:19576",timeout_secs=15)
mcparr-dev-mock-server --port 19576 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="overseerr-submit-request",expected_exit_code=0)
OVERSEERR_URL=http://127.0.0.1:19576 OVERSEERR_API_KEY=test-key \
    overseerr-mcparr call submit_request --arg mediaType=movie --arg mediaId=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="overseerr-submit-request",stream=stdout)
{
  "id": 1,
  "status": "pending"
}
```
