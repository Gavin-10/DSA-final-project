#!/bin/sh
# bench-cli.sh: Run Rust algorithm equivalence and release-mode timing tests from the CLI.
# Usage: sh .agents/scripts/bench-cli.sh [test_filter]
# Requires: cargo/rust toolchain.

set -eu

FILTER="${1:-}"

echo "==> Running Rust tests in release mode (LTO + opt-level 3)..."
if [ -n "$FILTER" ]; then
  cargo test --manifest-path src-tauri/Cargo.toml --release "$FILTER" -- --nocapture
else
  cargo test --manifest-path src-tauri/Cargo.toml --release -- --nocapture
fi
