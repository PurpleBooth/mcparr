# get_full_status

`get_full_status` fetch the full status object (speed, disk space, queue summary) from sabnzbd.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-get-full-status",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call get_full_status
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-get-full-status",stream=stdout)
{
  "status": {
    "diskspace1": 100.0,
    "diskspace2": 200.0,
    "noofslots": 1,
    "paused": false,
    "queued": true,
    "speed": "2.4 MB/s",
    "speed_abs": 2.4,
    "timeleft": "0:05:00"
  }
}
```
