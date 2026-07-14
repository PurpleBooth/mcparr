//! Transport layer for `mcparr` `MCP` servers.
//!
//! Supports three transports, two of which are behind feature flags so that
//! stdio-only deployments do not compile the `HTTP`/`TLS` dependency stack:
//!
//! - **stdio** *(default)* — newline-delimited `JSON-RPC` over standard
//!   input/output (the default, and the transport the `MCP` specification
//!   recommends for local process servers). Always available.
//! - **`HTTP`** *(feature `http`)* — the `MCP` Streamable `HTTP` transport,
//!   served via `axum` on a configurable bind address. Suitable for local
//!   network access.
//! - **`HTTPS`** *(feature `tls`)* — same as `HTTP` but wrapped in `TLS` via
//!   `rustls`. Suitable for remote access through a reverse proxy or direct
//!   exposure. Enables `http` automatically.
//!
//! # Feature flags
//!
//! | Feature | Default | Description |
//! |---------|---------|-------------|
//! | `stdio` | yes     | `stdio` transport (always available) |
//! | `http`  | no      | `HTTP` transport via `axum` |
//! | `tls`   | no      | `HTTPS` transport via `rustls` (implies `http`) |

mod error;
mod serve;

pub use error::TransportError;
pub use serve::{Transport, TransportConfig, serve};
