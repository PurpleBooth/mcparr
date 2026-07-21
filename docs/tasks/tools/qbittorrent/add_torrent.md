# add_torrent

`add_torrent` add a torrent by magnet link or torrent file url. It takes a required `url` argument.

## What it returns

Start a mock qBittorrent upstream:

```shell,background(name="qbittorrent-mock",ready_when="port:19624",timeout_secs=15)
mcparr-dev-mock-server --port 19624 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="qbittorrent-add-torrent",expected_exit_code=0)
QBITTORRENT_URL=http://127.0.0.1:19624 QBITTORRENT_USERNAME=admin QBITTORRENT_PASSWORD=test-key \
    qbittorrent-mcparr call add_torrent --arg url='magnet:?xt=urn:btih:abcdef1234567890'
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="qbittorrent-add-torrent",stream=stdout)
{
  "added": "magnet:?xt=urn:btih:abcdef1234567890"
}
```
