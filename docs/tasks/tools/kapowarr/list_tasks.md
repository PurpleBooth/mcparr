# list_tasks

`list_tasks` list scheduled and running tasks in kapowarr.

## What it returns

Start a mock Kapowarr upstream:

```shell,background(name="kapowarr-mock",ready_when="port:19512",timeout_secs=15)
mcparr-dev-mock-server --port 19512 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="kapowarr-list-tasks",expected_exit_code=0)
KAPOWARR_URL=http://127.0.0.1:19512 KAPOWARR_API_KEY=test-key \
    kapowarr-mcparr call list_tasks
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="kapowarr-list-tasks",stream=stdout)
[
  {
    "id": 1,
    "name": "library_scan"
  }
]
```
