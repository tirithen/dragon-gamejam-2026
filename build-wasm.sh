#!/bin/bash
set -euo pipefail

BINARY="${1:-dragonfire}"

cargo build --release --target wasm32-unknown-unknown

rm -rf ./out "${BINARY}.zip"
wasm-bindgen --no-typescript --target web \
  --out-dir ./out/ \
  --out-name "${BINARY}" \
  "./target/wasm32-unknown-unknown/release/${BINARY}.wasm"

wasm-opt -Oz \
  --enable-bulk-memory \
  --enable-nontrapping-float-to-int \
  -o "./out/${BINARY}_bg.wasm" "./out/${BINARY}_bg.wasm"

cp -r assets ./out/
cp index.html ./out/
(cd out && zip -rq "../${BINARY}.zip" .)
