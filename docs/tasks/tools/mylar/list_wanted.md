# list_wanted

`list_wanted` list comics currently marked as wanted in mylar3.

## What it returns

Start a mock Mylar3 upstream:

```shell,background(name="mylar-mock",ready_when="port:19544",timeout_secs=15)
mcparr-dev-mock-server --port 19544 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="mylar-list-wanted",expected_exit_code=0)
MYLAR_URL=http://127.0.0.1:19544/mylar/ MYLAR_API_KEY=test-key \
    mylar-mcparr call list_wanted
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="mylar-list-wanted",stream=stdout)
[
  {
    "ComicName": "Wanted Comic"
  }
]
```
