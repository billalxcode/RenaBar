#!/usr/bin/env bash
# RenaBar quality gate: formatting, 10-line functions, clippy, tests.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --check
python3 scripts/check_fn_len.py
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
