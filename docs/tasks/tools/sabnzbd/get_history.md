# get_history

`get_history` fetch the download history from the sabnzbd instance.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-get-history",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call get_history
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-get-history",stream=stdout)
{
  "history": {
    "noofslots": 1,
    "slots": [
      {
        "bytes": 1073741824,
        "name": "completed-download.zip",
        "nzo_id": "SABnzbd_nzo_hist1",
        "path": "/downloads/completed/completed-download",
        "size": "1.0 GB",
        "status": "Completed"
      }
    ]
  }
}
```
