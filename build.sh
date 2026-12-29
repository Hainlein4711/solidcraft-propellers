#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/propellers.wasm -o propellers/propellers.wasm
"$CLI" plugin check propellers
"$CLI" plugin test propellers --require-cases
rm -f propellers.zip
(cd propellers && zip -rq ../propellers.zip plugin.json propellers.wasm icons)
echo "done: propellers.zip"
