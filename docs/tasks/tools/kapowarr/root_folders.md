# root_folders

`root_folders` list configured root folders in kapowarr.

## What it returns

Start a mock Kapowarr upstream:

```shell,background(name="kapowarr-mock",ready_when="port:19512",timeout_secs=15)
mcparr-dev-mock-server --port 19512 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="kapowarr-root-folders",expected_exit_code=0)
KAPOWARR_URL=http://127.0.0.1:19512 KAPOWARR_API_KEY=test-key \
    kapowarr-mcparr call root_folders
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="kapowarr-root-folders",stream=stdout)
[
  {
    "folder": "/comics",
    "id": 1
  }
]
```
