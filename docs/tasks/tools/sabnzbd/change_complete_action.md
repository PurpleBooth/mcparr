# change_complete_action

`change_complete_action` change the post-complete action for a job in the sabnzbd queue. It takes a required `action` argument.

## What it returns

Start a mock SABnzbd upstream:

```shell,background(name="sabnzbd-mock",ready_when="port:19608",timeout_secs=15)
mcparr-dev-mock-server --port 19608 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="sabnzbd-change-complete-action",expected_exit_code=0)
SABNZBD_URL=http://127.0.0.1:19608 SABNZBD_API_KEY=test-key \
    sabnzbd-mcparr call change_complete_action --arg action=None
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="sabnzbd-change-complete-action",stream=stdout)
{
  "action": "0",
  "status": true
}
```
