# Names in the C library are the names of the header, and each language has its functions.
step "language parity: header, library, language folders"
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
python3 -I tools/check_language_functions.py --exports target/release/libricemath_nufft_capi.so
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
ruff check --config tools/lint/ruff.toml tools/check_language_functions.py
