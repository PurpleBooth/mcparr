# request_count

`request_count` fetch request counts (pending, approved, etc.).

## What it returns

Start a mock Seerr upstream:

```shell,background(name="seerr-mock",ready_when="port:19592",timeout_secs=15)
mcparr-dev-mock-server --port 19592 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="seerr-request-count",expected_exit_code=0)
SEERR_URL=http://127.0.0.1:19592 SEERR_API_KEY=test-key \
    seerr-mcparr call request_count
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="seerr-request-count",stream=stdout)
{
  "pending": 2,
  "total": 5
}
```
