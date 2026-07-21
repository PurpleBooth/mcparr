# set_speed_limit

`set_speed_limit` set the sabnzbd download speed limit. It takes a required `limit` argument.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-set-speed-limit",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call set_speed_limit --arg limit=50
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-set-speed-limit",stream=stdout)
{
  "config": {
    "speedlimit": "50"
  },
  "status": true
}
```
