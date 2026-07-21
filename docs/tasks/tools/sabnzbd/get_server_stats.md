# get_server_stats

`get_server_stats` fetch per-server download statistics from sabnzbd.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-get-server-stats",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call get_server_stats
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-get-server-stats",stream=stdout)
{
  "day": 1342177280,
  "month": 5368709120,
  "servers": [
    {
      "day": 1342177280,
      "month": 5368709120,
      "servername": "main",
      "total": 10737418240,
      "week": 2684354560
    }
  ],
  "total": 10737418240,
  "week": 2684354560
}
```
