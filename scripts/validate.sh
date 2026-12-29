#!/usr/bin/env bash
# Équivalent Linux de validate.ps1.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

step() {
    local name=$1
    shift
    printf '\n===== %s =====\n' "$name"
    "$@" || { printf '[FAIL] %s\n' "$name" >&2; exit 1; }
    printf '[PASS] %s\n' "$name"
}

step "Formatting" cargo fmt --all -- --check
step "Unit tests" cargo test
step "WASM check" cargo check --target wasm32-unknown-unknown
step "Clippy" cargo clippy --all-targets --target wasm32-unknown-unknown -- -D warnings
step "Release build" trunk build --release

printf '\nAll validation steps passed.\n'
