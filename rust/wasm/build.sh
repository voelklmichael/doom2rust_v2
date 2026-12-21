#!/bin/bash
# Builds the wasm module and the JS glue into wasm/web/pkg (needs the wasm32-unknown-unknown target and wasm-bindgen-cli).
# Serve wasm/web with any static file server and open index.html, e.g.: python3 -m http.server -d wasm/web
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p doom-wasm
wasm-bindgen --target "${TARGET:-web}" --out-dir "wasm/${OUT:-web/pkg}" target/wasm32-unknown-unknown/release/doom_wasm.wasm
