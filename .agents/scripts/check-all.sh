#!/bin/sh
# check-all.sh: Runs full project verification (Cargo dependency audit, Rust tests, clippy, and SvelteKit typechecks).
# Usage: sh .agents/scripts/check-all.sh
# Requires: cargo, npm

set -eu

echo "==> Checking src-tauri/Cargo.toml for unauthorized external crates (OVR-02)..."
DEPENDENCY_COUNT=$(awk '/^\[dependencies\]/{flag=1; next} /^\[/{flag=0} flag && /^[a-zA-Z0-9_-]+[[:space:]]*=/ {count++} END {print count+0}' src-tauri/Cargo.toml)
if [ "$DEPENDENCY_COUNT" -gt 4 ]; then
  echo "ERROR: src-tauri/Cargo.toml has $DEPENDENCY_COUNT dependencies (expected 4: tauri, tauri-plugin-opener, serde, serde_json)." >&2
  exit 1
fi

echo "==> Running Rust unit tests (PAR-06, BMK-06)..."
cargo test --manifest-path src-tauri/Cargo.toml

echo "==> Running Rust clippy..."
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings

echo "==> Running SvelteKit and TypeScript checks (UI-06)..."
npm run check

echo "==> All checks passed."
