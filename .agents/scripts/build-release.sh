#!/bin/sh
# build-release.sh: Build the static SvelteKit frontend and Tauri desktop release bundle.
# Usage: sh .agents/scripts/build-release.sh
# Requires: node/npm, cargo/rust toolchain, Tauri system dependencies.

set -eu

echo "==> Verifying project before release build..."
sh .agents/scripts/check.sh

echo "==> Building Tauri desktop application..."
npm run tauri build
