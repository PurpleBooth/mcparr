# add_volume

`add_volume` add a volume to kapowarr by comicvine id and root folder. It takes a required `comicvine_id` argument.

## What it returns

Start a mock Kapowarr upstream:

```shell,background(name="kapowarr-mock",ready_when="port:19512",timeout_secs=15)
mcparr-dev-mock-server --port 19512 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="kapowarr-add-volume",expected_exit_code=0)
KAPOWARR_URL=http://127.0.0.1:19512 KAPOWARR_API_KEY=test-key \
    kapowarr-mcparr call add_volume --arg comicvine_id=1234 --arg root_folder_id=1
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="kapowarr-add-volume",stream=stdout)
{
  "id": 1,
  "title": "Added Volume"
}
```
