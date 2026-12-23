Plan: add wasm/examples/fixture_results.rs (native program, uses the wasm package transport that calls the Rust core), wasm/tests/fixture_results.rs (includes the program by path), a docs/c-api.md section.
Each fixture row gives one R line, f64 precision; tolerance per row kind as in the Rust tests; exceptions const is empty.
cargo test --workspace in tools/gate.sh already runs the wasm package tests, so no gate step is added.
