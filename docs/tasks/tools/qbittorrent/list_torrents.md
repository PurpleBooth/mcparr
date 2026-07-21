# list_torrents

`list_torrents` list all torrents from the qbittorrent instance (authenticates first).

## What it returns

Start a mock qBittorrent upstream:

```shell,background(name="qbittorrent-mock",ready_when="port:19624",timeout_secs=15)
mcparr-dev-mock-server --port 19624 --api-key test-key
```

Then call the tool through the binary, pointing it at the mock:

```shell,script(name="qbittorrent-list-torrents",expected_exit_code=0)
QBITTORRENT_URL=http://127.0.0.1:19624 QBITTORRENT_USERNAME=admin QBITTORRENT_PASSWORD=test-key \
    qbittorrent-mcparr call list_torrents
```

The mock returns a deterministic response, which the tool serialises as
pretty-printed JSON:

```text,verify(script_name="qbittorrent-list-torrents",stream=stdout)
[
  {
    "hash": "a1b2c3d4e5f6",
    "name": "test.torrent",
    "state": "downloading",
    "added_on": 1700000000,
    "size": 1000000000,
    "progress": 0.5,
    "dlspeed": 500000,
    "upspeed": 10000,
    "category": "tv",
    "ratio": 1.2
  }
]
```
