//! Transport layer for `mcparr` `MCP` servers.
//!
//! Supports three transports:
//!
//! - **stdio** — newline-delimited `JSON-RPC` over standard input/output (the
//!   default, and the transport the `MCP` specification recommends for local
//!   process servers).
//! - **`HTTP`** — the `MCP` Streamable `HTTP` transport, served via `axum` on a
//!   configurable bind address. Suitable for local network access.
//! - **`HTTPS`** — same as `HTTP` but wrapped in `TLS` via `rustls`. Suitable
//!   for remote access through a reverse proxy or direct exposure.

mod error;
mod serve;

pub use error::TransportError;
pub use serve::{Transport, TransportConfig, serve};
