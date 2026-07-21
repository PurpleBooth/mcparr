# Architecture

> Intention, structure, and design principles for `mcparr`.

## Intention

`mcparr` is a set of [Model Context Protocol](https://modelcontextprotocol.io)
(MCP) servers for the *arr media-management stack — Sonarr, Radarr,
Lidarr, LazyLibrarian, SABnzbd, qBittorrent, Prowlarr, Overseerr,
Readarr, Whisparr, Bazarr, Mylar, Kapowarr, and Nzbget. One
codebase, one binary per service.

### Why it exists

The *arr web UIs are complex and inconsistent across services. When
something goes wrong — a download stalled, a series disappeared from the
library, the queue is backing up — the operator has to log into several
dashboards, navigate different menu structures, and piece together what
happened. `mcparr` replaces that with a single conversational interface: you
ask an LLM "what's stuck in the Sonarr queue?" and it calls the right tool,
formats the answer, and suggests a fix.

The same interface helps non-technical users. Instead of learning where
Radarr hides the "wanted missing" list, they just ask. The MCP server handles
the API translation, authentication, and permission enforcement.

### Design stance

Existing MCP servers for the *arr stack are mostly Python/FastMCP
projects that focus on write operations (adding media, managing torrents) and
require a runtime dependency tree. `mcparr` takes the opposite stance on every
axis:

| Dimension | Existing servers | mcparr |
|-----------|-----------------|--------|
| Language | Python + deps | Rust, single static binary |
| Default access | Read + write | Read-only by default |
| Contract safety | None | Validated against upstream OpenAPI specs |
| Test quality | Untested | Mutation-tested with `cargo-mutants` |
| Deployment | Per-service script | One binary, env-var config, container-ready |

## Architecture diagram

```mermaid
graph TB
    subgraph Client["MCP Client"]
        LLM["LLM / Agent<br/>Claude Desktop, Cursor, Cline"]
    end

    subgraph Server["mcparr binary (e.g. sonarr)"]
        BIN["Shared Binary Framework<br/>mcparr-bin<br/>CLI parse · config validate · build server · select transport"]
        SVC["Thin Service Binary<br/>sonarr / radarr / lidarr / …<br/>ServiceConfig + tool factory"]
        CFG["Config Validation<br/>mcparr-config"]
        TRANS["Transport Layer<br/>mcparr-transport<br/>stdio · HTTP · HTTPS"]
        AUTH["Auth Chain<br/>mcparr-auth<br/>OIDC/JWKS · static token · issuer"]
        MCP["MCP Server Core<br/>mcparr-server<br/>access-mode gate + dispatch"]
        TOOLS["Tool Handler<br/>mcparr-tools<br/>ServarrTools, QbittorrentTools, …"]
        CLIENT["Typed HTTP Client<br/>mcparr-client<br/>ServarrClient, QbittorrentClient, …"]
    end

    subgraph Upstream["Upstream Service"]
        API["REST API<br/>e.g. Sonarr :8989"]
    end

    subgraph SchemaGen["Build-time"]
        SG["mcparr-dev-schema-gen"]
        SPECS["OpenAPI 3.0 specs<br/>(upstream)"]
        FIXTURES["JSON Schema fixtures<br/>(tests/schemas/)"]
    end

    subgraph Test["Test & docs time"]
        MOCK["mcparr-dev-mock<br/>in-process HTTP server"]
        LISTTOOLS["mcparr-dev-list-tools<br/>formats tools/list for docs"]
        BAZHELP["bazarr-docs-helper<br/>scrapes Bazarr API docs"]
    end

    SVC -->|"run_service()"| BIN
    BIN --> CFG
    BIN -->|"build McpServer + auth"| MCP
    BIN -->|"serve()"| TRANS

    LLM -->|"JSON-RPC over<br/>stdio / HTTP"| TRANS
    TRANS --> MCP
    MCP -->|"initialize handshake"| AUTH
    MCP -->|"tools/call"| TOOLS
    TOOLS --> CLIENT
    CLIENT -->|"HTTP + API key<br/>+ optional OAuth2"| API

    SPECS --> SG
    SG --> FIXTURES
    FIXTURES --> MOCK
    MOCK -.->|"integration tests"| CLIENT
    MOCK -.->|"integration tests"| TOOLS
    LISTTOOLS -.->|"docs verified output"| SVC
    BAZHELP -.->|"API spec"| SG

    style Server fill:#1a1a2e,stroke:#e94560,color:#eee
    style Upstream fill:#16213e,stroke:#0f3460,color:#eee
    style SchemaGen fill:#0f3460,stroke:#e94560,color:#eee
    style Test fill:#1a1a2e,stroke:#533483,color:#eee
```

### Request flow (example: "list my Sonarr series")

```mermaid
sequenceDiagram
    participant LLM as LLM / Client
    participant T as Transport (stdio)
    participant S as McpServer
    participant H as ServarrTools
    participant C as ServarrClient
    participant API as Sonarr API

    LLM->>T: initialize
    T->>S: ServerHandler::initialize
    S->>S: check auth chain (if configured)
    S-->>LLM: serverInfo + capabilities

    LLM->>T: tools/list
    T->>S: list_tools
    S->>H: ToolHandler::tools()
    S-->>LLM: [list_series, system_status, ...]

    LLM->>T: tools/call "list_series"
    T->>S: call_tool
    S->>S: AccessMode.permits(Query) → ✓
    S->>H: ToolHandler::call("list_series")
    H->>C: list_series()
    C->>API: GET /api/v3/series (X-Api-Key)
    API-->>C: [{ title, status, ... }]
    C-->>H: Vec<Series>
    H-->>S: Ok(JSON content)
    S-->>T: CallToolResult
    T-->>LLM: result
```

### Component responsibilities

| Crate | Role | Depends on |
|-------|------|------------|
| **mcparr-config** | Validate URL and API-key settings; emit `miette` diagnostics with suggested fixes | — |
| **mcparr-bin** | Shared binary framework: CLI parsing, config validation, server + auth wiring, transport selection, `list`/`call` subcommands | mcparr-auth, mcparr-client, mcparr-config, mcparr-server, mcparr-transport, rmcp |
| **mcparr-auth** | OIDC/JWKS token validation, static-token auth, built-in JWT issuer | jsonwebtoken |
| **mcparr-server** | Core MCP server: `ToolHandler` trait, `AccessMode` gate, JSON-RPC dispatch via rmcp | mcparr-auth, rmcp |
| **mcparr-client** | Typed async HTTP clients for each API family (Servarr, qBittorrent, SABnzbd, …) | reqwest |
| **mcparr-tools** | MCP tool definitions wrapping typed clients; implements `ToolHandler` | mcparr-client, mcparr-server |
| **mcparr-transport** | stdio / HTTP / HTTPS transport; TLS via rustls; optional OAuth2 issuer endpoints | mcparr-auth, rmcp, axum |
| **mcparr-dev-mock** | In-process mock HTTP server for integration tests | axum |
| **mcparr-dev-schema-gen** | Build-time tool: downloads upstream OpenAPI specs, extracts JSON Schemas | ureq |
| **lidarr, sonarr, …** | Thin binary crates: define a `ServiceConfig` + tool factory, then call `run_service()` | mcparr-bin, mcparr-tools |

### API families

The clients group services by shared REST contract:

| Family | Services | Auth header |
|--------|----------|-------------|
| **Servarr** | Sonarr, Radarr, Lidarr, Prowlarr, Readarr, Whisparr | `X-Api-Key` |
| **qBittorrent** | qBittorrent | Session cookie (login flow) |
| **SABnzbd** | SABnzbd | `apikey` query param |
| **Overseerr** | Overseerr / Seerr | `X-Api-Key` |
| **LazyLibrarian** | LazyLibrarian | API key |
| **Others** | Bazarr, Mylar, Kapowarr, Nzbget | Service-specific |

## Key principles

### 1. Read-only by default, safe to hand to an LLM

Every tool belongs to one of three categories:

| `ToolCategory` | Examples | Permitted in |
|----------------|----------|-------------|
| `Query` | list_series, system_status, queue | all modes |
| `MediaManagement` | add_series, refresh_series, rename | media-management, full |
| `Settings` | update_settings, rotate_api_key, restart | full only |

The `AccessMode` enum (`ReadOnly` → `MediaManagement` → `FullAccess`) forms a
hierarchy. The server checks `AccessMode::permits(category)` **before**
dispatching to the handler — blocked tools never reach the client or the
upstream service. The default mode is `FullAccess`, but `--read-only` is the
recommended deployment mode for handing the server to an LLM. This is a core
safety guarantee: you can give an LLM read access to your media library without
worrying about it deleting anything.

This maps directly to the design requirement: you can select what access to
give people (e.g. read-only vs full control).

### 2. One binary per service

Each service gets its own binary (`lidarr`, `sonarr`, …) rather than a single
multi-service process. This follows the MCP model (one server per process over
stdio) and Kubernetes deployment practice (one pod per service). A crash in one
binary cannot take down another service, and credentials are isolated per
process.

### 3. Contract-validated against upstream specs

The `mcparr-dev-schema-gen` build tool downloads upstream OpenAPI 3.0 specs
(currently the Sonarr spec as the canonical Servarr contract), extracts the
relevant component schemas, resolves all `$ref` references, and writes them as
JSON Schema fixtures. Integration tests then validate the mock server's JSON
output against these schemas. If an upstream service changes its API shape, the
contract tests fail before code ships. Run `just refresh-schemas` after
upgrading a service to catch contract drift.

### 4. Mutation-tested

Line coverage measures whether code was *executed*, not whether tests *check
the right things*. `cargo-mutants` injects small bugs (flip `<` to `<=`,
replace `==` with `!=`, delete `!`) and verifies the test suite catches each
one. A surviving mutant means a test gap that coverage tools would call "100%
covered." Run `just mutants` on the shared library crates.

### 5. Layered architecture with testable seams

The `ToolHandler` trait decouples the MCP protocol layer (rmcp's
`ServerHandler`) from service-specific tool logic (`mcparr-tools`). The
dispatch core (`McpServer::handle_call`) takes plain arguments — not a
`RequestContext` — so it can be unit-tested directly without transport or I/O.
Adding a new service means implementing `ToolHandler` and writing a thin binary
crate; no changes to `mcparr-server` are needed.

### 6. Operator-friendly errors

All error types implement `miette::Diagnostic` with a `#[diagnostic(help(...))]`
that names the specific environment variable or flag to fix. An operator sees
not just "invalid URL" but "set LIDARR_URL to a value beginning with http:// or
https://" — actionable guidance for every failure mode.

### 7. Transport-auth separation

Authentication is only meaningful for HTTP/HTTPS transports. On stdio, the OS
already controls access via process ownership, so the binaries never attach
authenticators when the transport is stdio — the `initialize` handshake skips
credential validation entirely. This avoids the risk of credential exposure on
a local transport where there is no security benefit. The auth chain is
composable: OIDC/JWKS bearer tokens, static tokens, and a built-in JWT issuer
can be mixed and matched via `with_authenticator()` without touching the core
server.

### 8. Clippy pedantic, fmt-clean, audit-clean

The workspace denies all clippy lints at `all` + `pedantic` severity. CI runs
across stable, beta, and nightly Rust, plus `cargo audit` for advisories and
`trivy` for secrets and misconfigurations. Every binary is smoke-tested for
cosign signing on every push.

## Integration with not-another-openapi-proxy

`mcparr` is designed to sit behind
[not-another-openapi-proxy](https://codeberg.org/PurpleBooth/not-another-openapi-proxy)
when additional API-traffic validation is desired. The proxy validates HTTP
requests/responses against the upstream OpenAPI spec before they reach the
*arr service, catching malformed requests at the network boundary. The OAuth2
support in `mcparr-client` (`TokenManager`) obtains bearer tokens for upstreams
behind such an auth proxy, so the proxy can enforce authentication while mcparr
handles the MCP protocol translation.
