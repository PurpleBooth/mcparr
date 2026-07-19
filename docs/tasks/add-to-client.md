# Add an mcparr server to an MCP client

> Task: connect a running `mcparr` binary to an `MCP` client so you can ask an
> `LLM` about your media library.

`mcparr` servers speak `MCP` over `stdio`. You add them to an `MCP` client the
same way you add any `stdio` `MCP` server: point the client at the binary and
pass the connection settings as environment variables or command-line flags.

## Build

```shell,script(name="build")
cargo build
```

## Claude Desktop

Add an entry to `~/Library/Application Support/Claude/claude_desktop_config.json`
(macOS) or `~/.config/Claude/claude_desktop_config.json` (Linux):

```json,skip()
{
  "mcpServers": {
    "sonarr": {
      "command": "/path/to/mcparr/target/debug/sonarr-mcparr",
      "env": {
        "SONARR_URL": "http://sonarr:8989",
        "SONARR_API_KEY": "your-api-key"
      }
    },
    "radarr": {
      "command": "/path/to/mcparr/target/debug/radarr-mcparr",
      "env": {
        "RADARR_URL": "http://radarr:7878",
        "RADARR_API_KEY": "your-api-key"
      }
    }
  }
}
```

Restart Claude Desktop. The tools appear as `list_series` and `system_status`.

## Cursor

Add entries to `~/.cursor/mcp.json`:

```json,skip()
{
  "mcpServers": {
    "lidarr": {
      "command": "/path/to/mcparr/target/debug/lidarr-mcparr",
      "env": {
        "LIDARR_URL": "http://lidarr:8686",
        "LIDARR_API_KEY": "your-api-key"
      }
    }
  }
}
```

## Cline (VS Code)

Add entries to the Cline `MCP` settings (`~/.config/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json`):

```json,skip()
{
  "mcpServers": {
    "qbittorrent": {
      "command": "/path/to/mcparr/target/debug/qbittorrent-mcparr",
      "env": {
        "QBITTORRENT_URL": "http://qbittorrent:8080",
        "QBITTORRENT_USERNAME": "admin",
        "QBITTORRENT_PASSWORD": "your-password"
      }
    }
  }
}
```

## Generic stdio client

Any `MCP` client that supports `stdio` transport can launch a `mcparr` binary
directly. The server reads `JSON-RPC` messages from stdin and writes responses
to stdout.

```shell,script(name="stdin-initialize")
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}' \
    | SONARR_URL=http://sonarr:8989 SONARR_API_KEY=*** target/debug/sonarr-mcparr \
    | grep -q '"tools"'
```

## Verify the server lists its tools

Given a `tools/list` request on stdin:

```shell,script(name="sonarr-tools-list")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SONARR_URL=http://sonarr:8989 SONARR_API_KEY=*** target/debug/sonarr-mcparr \
    | grep -q 'list_series'
```

```shell,script(name="sabnzbd-tools-list")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | SABNZBD_URL=http://sabnzbd:8080 SABNZBD_API_KEY=*** target/debug/sabnzbd-mcparr \
    | grep -q 'queue_status'
```

```shell,script(name="qbittorrent-tools-list")
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    | QBITTORRENT_URL=http://qbittorrent:8080 QBITTORRENT_USERNAME=admin QBITTORRENT_PASSWORD=test \
    | grep -q 'list_torrents'
```
