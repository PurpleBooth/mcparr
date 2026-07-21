# download_episode_subtitle

`download_episode_subtitle` search and download a subtitle for a specific episode in bazarr. It takes a required `seriesid` argument.

## What it returns

Start a mock Bazarr upstream:

```shell,background(name="bazarr-mock",ready_when="port:19496",timeout_secs=15)
mcparr-dev-mock-server --port 19496 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="bazarr-download-episode-subtitle",expected_exit_code=0)
BAZARR_URL=http://127.0.0.1:19496 BAZARR_API_KEY=test-key \
    bazarr-mcparr call download_episode_subtitle --arg seriesid=1,1,en
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="bazarr-download-episode-subtitle",stream=stdout)
{
  "result": "download queued"
}
```
