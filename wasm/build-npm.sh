#!/usr/bin/env bash
# Builds wasm/js/nufft.wasm for the npm package. Run it from any folder.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
python3 -I tools/gen_wasm_number_forms.py --check
cargo build --locked --release -p ricemath-nufft-wasm --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_nufft_wasm.wasm wasm/js/nufft.wasm
cp NOTICE wasm/js/NOTICE
