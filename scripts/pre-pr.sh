#!/usr/bin/env bash
set -euo pipefail

echo "==> [1/4] Rust Formatting"
cargo fmt --all -- --check

echo "==> [2/4] Workspace Check (Native + WASM)"
cargo check --workspace
cargo check --workspace --target wasm32-unknown-unknown

echo "==> [3/4] Clippy (-D warnings)"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> [4/4] Tests"
cargo test --workspace

echo "ALL PRE-PR CHECKS PASSED."
