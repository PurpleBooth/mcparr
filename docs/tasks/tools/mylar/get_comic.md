# get_comic

`get_comic` fetch details for a single comic in mylar3. It takes a required `id` argument.

## What it returns

Start a mock Mylar3 upstream:

```shell,background(name="mylar-mock",ready_when="port:19544",timeout_secs=15)
mcparr-dev-mock-server --port 19544 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="mylar-get-comic",expected_exit_code=0)
MYLAR_URL=http://127.0.0.1:19544/mylar/ MYLAR_API_KEY=test-key \
    mylar-mcparr call get_comic --arg id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="mylar-get-comic",stream=stdout)
{
  "ComicID": "1",
  "ComicName": "Test Comic"
}
```
