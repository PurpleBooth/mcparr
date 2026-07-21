# delete_torrent

`delete_torrent` delete a torrent by its info hash. It takes a required `hash` argument.

## What it returns

Start a mock qBittorrent upstream:

```shell,background(name="qbittorrent-mock",ready_when="port:19624",timeout_secs=15)
mcparr-dev-mock-server --port 19624 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="qbittorrent-delete-torrent",expected_exit_code=0)
QBITTORRENT_URL=http://127.0.0.1:19624 QBITTORRENT_USERNAME=admin QBITTORRENT_PASSWORD=test-key \
    qbittorrent-mcparr call delete_torrent --arg hash=abcdef1234567890abcdef1234567890abcdef12
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="qbittorrent-delete-torrent",stream=stdout)
{
  "deleted": "abcdef1234567890abcdef1234567890abcdef12"
}
```
