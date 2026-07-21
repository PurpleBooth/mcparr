# search_wanted

`search_wanted` force a search for all wanted books in lazylibrarian.

## What it returns

Start a mock LazyLibrarian upstream:

```shell,background(name="lazylibrarian-mock",ready_when="port:19528",timeout_secs=15)
mcparr-dev-mock-server --port 19528 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="lazylibrarian-search-wanted",expected_exit_code=0)
LAZYLIBRARIAN_URL=http://127.0.0.1:19528/lazylibrarian/ LAZYLIBRARIAN_API_KEY=test-key \
    lazylibrarian-mcparr call search_wanted
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="lazylibrarian-search-wanted",stream=stdout)
{
  "result": "OK"
}
```
