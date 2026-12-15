#!/bin/sh
# Build the game for browsers. Afterwards web/ is the whole site: upload it as it is.
# Needs, once: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")"
# Every browser since 2023 has SIMD, and it draws faster.
# Panic messages name source files; leave out where they are on this computer.
RUSTFLAGS="-C target-feature=+simd128 --remap-path-prefix=$HOME=~" cargo build --profile web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/web/tractor-parade.wasm web/
# The licences that must go with it; web/licences.html links to them.
cp LICENSE web/LICENSE.txt
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" web/rust-library-licences.html
chmod 644 web/*
echo "Built web/. To try it: python3 -m http.server -d web"
