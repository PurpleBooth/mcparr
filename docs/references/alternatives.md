# Alternatives and architecture decisions

> Reference spec: alternative approaches to bridging media services to `MCP`,
> and why `mcparr` chose its current architecture.

## Build

```shell,script(name="build")
cargo build
```

## What `mcparr` does

`mcparr` is a set of `MCP` server binaries — one per media service — that expose
read-only operations (list series, check queue status, view torrents) to `MCP`
clients like `Claude Desktop`. Each binary speaks the `MCP` `JSON-RPC` protocol
over `stdio`, wraps the upstream service's `REST` `API` with a typed `Rust`
client, and validates all configuration before starting.

## Alternative approaches

### Existing MCP servers for the *arr stack

Several `MCP` servers for `Sonarr`/`Radarr`/`Lidarr` already exist:

- **mcp-arr** (`aplaceforallmystuff/mcp-arr`) — a `Python`/`FastMCP` server
  covering `Sonarr`, `Radarr`, and `Lidarr` with both write and read tools,
  including search, add-to-library, root folder listing, and quality profile
  selection. Supports `ChatGPT`-style remote `MCP` via generic search/fetch
  tools.

- **BerryKuipers/mcp_services_radarr_sonarr** — a `Python`/`FastMCP` server
  for `Radarr` and `Sonarr`, focused on natural-language querying and filtering
  by year, watched status, and actors.

- **Arr Assistant** (`omniwaifu`) — another `Python` server for `Radarr` and
  `Sonarr` with search, add, and root folder detection.

- **qbit-mcp** (`jabberjabberjabber/qbit-mcp`) — a `qBittorrent`-only server
  with search, download, and torrent management.

- **qbittorrent-mcp-rs** (`nicholaswilde/qbittorrent-mcp-rs`) — a `Rust`
  `qBittorrent` server that can manage multiple instances, with pause/resume,
  category, and tag operations.

**Why `mcparr` is different:**

- **Rust, not Python** — single static binary per service, no runtime
  dependency management, lower memory footprint.
- **Read-only by design** — the default tool set only queries; `--read-only`
  mode hard-blocks any future write tools at the dispatch layer using `MCP`
  `ToolAnnotations`.
- **Tested with mutation testing** — `cargo-mutants` proves the test suite
  catches injected bugs.
- **Contract-validated against upstream specs** — `OpenAPI` 3.0 specs are
  downloaded and the mock's `JSON` output is validated against extracted
  schemas, catching contract drift.
- **One workspace, many binaries** — shared core crates (`mcparr-server`,
  `mcparr-client`, `mcparr-tools`, `mcparr-config`) reduce duplication while
  keeping each binary small.

### Alternative: a single multi-service binary

Instead of one binary per service, a single binary could accept a `--service
sonarr` flag and multiplex.

**Pros:** one image, one deployment, fewer binaries to track.

**Cons:** larger blast radius (a crash takes down all services), harder to
isolate credentials, each `Kubernetes` pod runs one service anyway, and the
`MCP` protocol is designed for one server per process over `stdio`.

`mcparr` chose separate binaries because `MCP` clients spawn one server process
per configured server, and `Kubernetes` deployments scale per-service. Separate
binaries keep each deployment independent.

### Alternative: HTTP/SSE transport instead of stdio

`MCP` supports both `stdio` and `HTTP`/`SSE` transports. An `HTTP` server could
serve multiple clients.

**Pros:** multiple clients can share one server instance; no process spawning.

**Cons:** adds network surface area (port, `TLS`, auth), requires a running
daemon model rather than the simpler spawn-on-demand pattern, and most `MCP`
clients (`Claude Desktop`, `Cursor`, etc.) use `stdio` by default.

`mcparr` uses `stdio` because it is the simplest, most secure, and most widely
supported transport. The `rmcp` SDK supports `HTTP`/`SSE` if needed later.

### Alternative: direct API calls without MCP

Instead of `MCP`, an `LLM` could call the `REST` `API` directly via function
calling or tool use.

**Pros:** no `MCP` server to maintain.

**Cons:** the `LLM` must know each service's `API` schema (they differ between
`Sonarr` v3, `Lidarr` v1, `qBittorrent` v2, etc.), credentials must be passed
to the model context, and there is no read-only guardrail. `MCP` centralises
the tool definitions, credential handling, and permission model in the server
rather than the client.

## Architecture decisions

### Why rmcp (the official Rust SDK)?

`rmcp` (`modelcontextprotocol/rust-sdk`) is the official `Rust` implementation
of the `MCP` specification. It handles `JSON-RPC` framing, the `initialize`
handshake, transport negotiation, and capability advertisement. Using it means
`mcparr` is spec-compliant by construction rather than reimplementing the
protocol.

### Why a `ToolHandler` trait?

The `ToolHandler` trait decouples the `MCP` protocol layer (`rmcp`
`ServerHandler`) from the service-specific tool logic (`mcparr-tools`). This
allows:
- Unit-testing dispatch logic without `I/O` (the `handle_call` method takes
  plain arguments, not a `RequestContext`)
- Adding new services without touching the server crate
- The read-only guard to live in one place (the server) rather than each tool

### Why contract validation?

The `Servarr` family publishes `OpenAPI` 3.0 specs. `mcparr-schema-gen`
downloads these, extracts the relevant component schemas, and writes them as
`JSON Schema` fixtures. The integration tests then validate the mock server's
`JSON` output against these schemas. If an upstream service changes its `API`
shape, the contract tests fail before the code ships.

### Why mutation testing?

Line coverage measures whether code was *executed*, not whether the tests
*check the right things*. `cargo-mutants` injects small bugs (flip `<` to `<=`,
replace `==` with `!=`, delete `!`) and verifies the test suite catches each
one. A surviving mutant means a test gap that coverage tools would call "100%
covered."
