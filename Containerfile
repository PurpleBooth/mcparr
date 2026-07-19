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
COPY --from=builder /build/target/release/lidarr-mcparr /usr/local/bin/lidarr-mcparr
COPY --from=builder /build/target/release/sonarr-mcparr /usr/local/bin/sonarr-mcparr
COPY --from=builder /build/target/release/radarr-mcparr /usr/local/bin/radarr-mcparr
COPY --from=builder /build/target/release/lazylibrarian-mcparr /usr/local/bin/lazylibrarian-mcparr
COPY --from=builder /build/target/release/sabnzbd-mcparr /usr/local/bin/sabnzbd-mcparr
COPY --from=builder /build/target/release/qbittorrent-mcparr /usr/local/bin/qbittorrent-mcparr
COPY --from=builder /build/target/release/prowlarr-mcparr /usr/local/bin/prowlarr-mcparr
COPY --from=builder /build/target/release/overseerr-mcparr /usr/local/bin/overseerr-mcparr
COPY --from=builder /build/target/release/mylar-mcparr /usr/local/bin/mylar-mcparr
COPY --from=builder /build/target/release/kapowarr-mcparr /usr/local/bin/kapowarr-mcparr
COPY --from=builder /build/target/release/bazarr-mcparr /usr/local/bin/bazarr-mcparr
COPY --from=builder /build/target/release/nzbget-mcparr /usr/local/bin/nzbget-mcparr
COPY --from=builder /build/target/release/readarr-mcparr /usr/local/bin/readarr-mcparr
COPY --from=builder /build/target/release/whisparr-mcparr /usr/local/bin/whisparr-mcparr

USER mcparr

# Default to lidarr as the entrypoint; override per-deployment
ENTRYPOINT ["lidarr-mcparr"]
