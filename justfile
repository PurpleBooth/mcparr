# Default: run the full local gate (format, lint, test, spec tests).
default: fmt lint test specdown

# Format every crate in the workspace with rustfmt.
fmt:
    cargo fmt --all
    cargo clippy --fix --allow-dirty --all-targets
    cargo fix --allow-dirty --all-targets

# Lint every target with clippy. The lint severity policy lives in the
# workspace `Cargo.toml` under `[workspace.lints.clippy]`; `--deny warnings`
# additionally fails on any plain rustc warning.
lint:
    cargo clippy --all-targets --all-features -- --deny warnings
    cargo check --all-targets --all-features

# Run the Rust test suite across the workspace.
cargo-test:
    cargo test --all-features

# Collect every specdown spec (root README plus docs/) using the native
# `shell()` builtin, then pass them to specdown.
specs := shell("echo README.md $(find docs -type f -name '*.md' | sort)")

# Run the specdown specification tests under docs/ and the root README.
specdown:
    specdown run {{specs}}

# Run tests
test: cargo-test specdown
    echo lgtm

# Re-download the upstream OpenAPI specs and regenerate the contract-validation
# JSON schemas. Run after upgrading a Servarr service to catch contract drift.
refresh-schemas:
    cargo run -p mcparr-dev-schema-gen

# Run mutation testing on the shared library crates to verify test quality.
mutants:
    cargo mutants -p mcparr-server -p mcparr-config -p mcparr-dev-schema-gen

# Run the integration tests: mcparr + not-another-openapi-proxy + stub server.
# Builds the proxy from source, then runs the specdown integration specs that
# exercise valid/invalid API calls, schema mismatches, content negotiation,
# and error responses end-to-end through the proxy.
test-integration:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "Building not-another-openapi-proxy from source..."
    cargo install --git https://codeberg.org/PurpleBooth/not-another-openapi-proxy.git \
        --root target/proxy-install not-another-openapi-proxy
    export PATH="$PATH:$(pwd)/target/proxy-install/bin"
    echo "Running integration specdown tests..."
    specdown run --temporary-workspace-dir \
        --add-path "$(pwd)/target/proxy-install/bin" \
        $(find docs -name '*integration*' -name '*.md' | sort)
