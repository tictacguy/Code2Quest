#!/bin/sh
# Build the online version into a folder of static files: the page, its script and style,
# and the game compiled to WebAssembly. Usage: tools/web/build-site.sh [OUT], default target/site.
set -eu
out=${1:-target/site}
cargo build -p c2q-web --target wasm32-unknown-unknown --profile web --locked
rm -rf "$out"
mkdir -p "$out"
cp src/web/page/online.html "$out/index.html"
cp src/web/page/app.js src/web/page/app.css "$out/"
cp docs/images/favicon-32.png "$out/favicon.png"
cp target/wasm32-unknown-unknown/web/c2q_web.wasm "$out/code2quest.wasm"
echo "Built $out/ ($(wc -c < "$out/code2quest.wasm" | tr -d ' ') bytes of WebAssembly)"
