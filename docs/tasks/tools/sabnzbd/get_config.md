# get_config

`get_config` fetch the sabnzbd configuration tree.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-get-config",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call get_config
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-get-config",stream=stdout)
{
  "config": {
    "misc": {
      "complete_dir": "/downloads/complete",
      "download_dir": "/downloads/incomplete",
      "speedlimit": "100"
    }
  }
}
```
