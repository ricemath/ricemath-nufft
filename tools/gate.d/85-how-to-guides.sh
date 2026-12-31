# Every complete guide example must print the result on its page.
step "task guides: Rust and Python examples and wrong-result checks"
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
RICEMATH_NUFFT_LIB="$PWD/target/release/libricemath_nufft_capi.so" python3 -I tools/document_examples.py
ruff check --config tools/lint/ruff.toml tools/document_examples.py
