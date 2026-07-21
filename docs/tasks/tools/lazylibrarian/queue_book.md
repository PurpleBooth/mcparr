# queue_book

`queue_book` mark a book as wanted in lazylibrarian. It takes a required `id` argument.

## What it returns

Start a mock LazyLibrarian upstream:

```shell,background(name="lazylibrarian-mock",ready_when="port:19528",timeout_secs=15)
mcparr-dev-mock-server --port 19528 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="lazylibrarian-queue-book",expected_exit_code=0)
LAZYLIBRARIAN_URL=http://127.0.0.1:19528/lazylibrarian/ LAZYLIBRARIAN_API_KEY=test-key \
    lazylibrarian-mcparr call queue_book --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="lazylibrarian-queue-book",stream=stdout)
{
  "result": "OK"
}
```
