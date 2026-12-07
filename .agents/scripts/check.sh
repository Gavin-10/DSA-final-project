#!/bin/sh
# check.sh: Run SvelteKit typechecks, Rust Clippy lints, and Rust unit tests.
# Usage: sh .agents/scripts/check.sh (or ./.agents/scripts/check.sh after chmod +x)
# Requires: node/npm, cargo/rust toolchain.

set -eu

echo "==> Running SvelteKit sync & svelte-check..."
npm run check

echo "==> Running cargo clippy..."
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings

echo "==> Running cargo test..."
cargo test --manifest-path src-tauri/Cargo.toml
