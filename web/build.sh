#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}"
cargo build --locked --release --no-default-features --target wasm32-unknown-unknown
site="$CARGO_TARGET_DIR/web"
mkdir -p "$site"
wasm-bindgen --target web --out-dir "$site" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/rlviser.wasm"
cp web/index.html "$site/"
echo "Built $site"
