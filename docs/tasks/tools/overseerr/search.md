# search

`search` search for media by term. It takes a required `query` argument.

## What it returns

Start a mock Overseerr upstream:

```shell,background(name="overseerr-mock",ready_when="port:19576",timeout_secs=15)
mcparr-dev-mock-server --port 19576 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="overseerr-search",expected_exit_code=0)
OVERSEERR_URL=http://127.0.0.1:19576 OVERSEERR_API_KEY=test-key \
    overseerr-mcparr call search --arg query=test
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="overseerr-search",stream=stdout)
{
  "results": [
    {
      "id": 1,
      "title": "Result"
    }
  ]
}
```
