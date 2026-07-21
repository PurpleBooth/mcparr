# queue_status

`queue_status` fetch the current download queue from the sabnzbd instance.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-queue-status",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call queue_status
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-queue-status",stream=stdout)
{
  "status": "Idle",
  "paused": false,
  "noofslots": 1,
  "speed": "0.0",
  "slots": [
    {
      "nzo_id": "SABnzbd_nzo_abc123",
      "filename": "test.zip",
      "status": "Downloading",
      "size": "1.0 GB",
      "sizeleft": "500 MB",
      "percentage": "50"
    }
  ]
}
```
