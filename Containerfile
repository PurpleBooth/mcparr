# Containerfile for mcparr MCP server binaries
# Multi-stage build: compile all service binaries, then package into a minimal image

FROM rust:1.85-slim AS builder

WORKDIR /build

# Install build dependencies
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config && rm -rf /var/lib/apt/lists/*

# Copy manifests first for better layer caching
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/

# Build all service binaries in release mode
RUN cargo build --release --bins

# Runtime stage - minimal image with just the binaries
FROM debian:bookworm-slim AS runtime

# Install ca-certificates for HTTPS connections to upstream media servers
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r mcparr && useradd -r -g mcparr -s /sbin/nologin mcparr

# Copy all service binaries from builder
COPY --from=builder /build/target/release/lidarr /usr/local/bin/lidarr
COPY --from=builder /build/target/release/sonarr /usr/local/bin/sonarr
COPY --from=builder /build/target/release/radarr /usr/local/bin/radarr
COPY --from=builder /build/target/release/lazylibrarian /usr/local/bin/lazylibrarian
COPY --from=builder /build/target/release/sabnzbd /usr/local/bin/sabnzbd
COPY --from=builder /build/target/release/qbittorrent /usr/local/bin/qbittorrent
COPY --from=builder /build/target/release/prowlarr /usr/local/bin/prowlarr
COPY --from=builder /build/target/release/overseerr /usr/local/bin/overseerr
COPY --from=builder /build/target/release/mylar /usr/local/bin/mylar
COPY --from=builder /build/target/release/kapowarr /usr/local/bin/kapowarr
COPY --from=builder /build/target/release/bazarr /usr/local/bin/bazarr
COPY --from=builder /build/target/release/nzbget /usr/local/bin/nzbget
COPY --from=builder /build/target/release/readarr /usr/local/bin/readarr
COPY --from=builder /build/target/release/whisparr /usr/local/bin/whisparr

USER mcparr

# Default to lidarr as the entrypoint; override per-deployment
ENTRYPOINT ["lidarr"]
