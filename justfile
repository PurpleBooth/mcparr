# Default: run the full local gate (format, lint, test, spec tests).
default: fmt lint test specdown

# Format every crate in the workspace with rustfmt.
fmt:
    cargo fmt --all
    cargo clippy --fix --allow-dirty --all-targets

# Lint every target with clippy. The lint severity policy lives in the
# workspace `Cargo.toml` under `[workspace.lints.clippy]`; `--deny warnings`
# additionally fails on any plain rustc warning.
lint:
    cargo clippy --all-targets --all-features -- --deny warnings

# Run the Rust test suite across the workspace.
test:
    cargo test --all-features

# Collect every specdown spec (root README plus docs/) using the native
# `shell()` builtin, then pass them to specdown.
specs := shell("echo README.md $(find docs -type f -name '*.md' | sort)")

# Run the specdown specification tests under docs/ and the root README.
specdown:
    specdown run {{specs}}

# Re-download the upstream OpenAPI specs and regenerate the contract-validation
# JSON schemas. Run after upgrading a Servarr service to catch contract drift.
refresh-schemas:
    cargo run -p mcparr-schema-gen

# Run mutation testing on the shared library crates to verify test quality.
mutants:
    cargo mutants -p mcparr-server -p mcparr-config -p mcparr-schema-gen
