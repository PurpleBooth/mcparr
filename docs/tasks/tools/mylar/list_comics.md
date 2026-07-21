# list_comics

`list_comics` list all comics monitored by the mylar3 instance.

## What it returns

Start a mock Mylar3 upstream:

```shell,background(name="mylar-mock",ready_when="port:19544",timeout_secs=15)
mcparr-dev-mock-server --port 19544 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="mylar-list-comics",expected_exit_code=0)
MYLAR_URL=http://127.0.0.1:19544/mylar/ MYLAR_API_KEY=test-key \
    mylar-mcparr call list_comics
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="mylar-list-comics",stream=stdout)
[
  {
    "ComicID": "1",
    "ComicName": "Test Comic"
  }
]
```
