#!/usr/bin/env bash
# Reproducible verification suite for DigitalTerraKey workspace:
# release tests, strict clippy (-D warnings), and all three wasm32 crate checks.
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "[1/5] cargo test --workspace --release"
cargo test --workspace --release

echo "[2/5] cargo clippy --workspace --all-targets -- -D warnings"
cargo clippy --workspace --all-targets -- -D warnings

echo "[3/5] cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features"
cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features

echo "[4/5] cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto"
cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto

echo "[5/5] cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave"
cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave

echo "All verification checks passed."
