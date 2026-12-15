#!/bin/sh
# Build the game for browsers. Afterwards web/ is the whole site: upload it as it is.
# Needs, once: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")"
# Every browser since 2023 has SIMD, and it draws faster.
RUSTFLAGS='-C target-feature=+simd128' cargo build --profile web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/web/tractor-parade.wasm web/
echo "Built web/. To try it: python3 -m http.server -d web"
