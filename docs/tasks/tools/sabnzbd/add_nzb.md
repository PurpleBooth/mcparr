# add_nzb

`add_nzb` add an nzb download by its url. It takes a required `url` argument.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-add-nzb",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call add_nzb --arg url=http://example.com/test.nzb
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-add-nzb",stream=stdout)
{
  "nzo_id": "SABnzbd_nzo_newjob"
}
```
