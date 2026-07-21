# search_volumes

`search_volumes` search the kapowarr volume library by query. It takes a required `query` argument.

## What it returns

Start a mock Kapowarr upstream:

```shell,background(name="kapowarr-mock",ready_when="port:19512",timeout_secs=15)
mcparr-dev-mock-server --port 19512 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="kapowarr-search-volumes",expected_exit_code=0)
KAPOWARR_URL=http://127.0.0.1:19512 KAPOWARR_API_KEY=test-key \
    kapowarr-mcparr call search_volumes --arg query=test
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="kapowarr-search-volumes",stream=stdout)
[
  {
    "comicvine_id": 1234,
    "id": 1,
    "title": "Test Volume"
  }
]
```
