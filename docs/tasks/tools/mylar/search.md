# search

`search` search comic vine for a comic by name in mylar3. It takes a required `name` argument.

## What it returns

Start a mock Mylar3 upstream:

```shell,background(name="mylar-mock",ready_when="port:19544",timeout_secs=15)
mcparr-dev-mock-server --port 19544 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="mylar-search",expected_exit_code=0)
MYLAR_URL=http://127.0.0.1:19544/mylar/ MYLAR_API_KEY=test-key \
    mylar-mcparr call search --arg name='Test Comic'
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="mylar-search",stream=stdout)
[
  {
    "ComicID": "99",
    "ComicName": "Search Result"
  }
]
```
