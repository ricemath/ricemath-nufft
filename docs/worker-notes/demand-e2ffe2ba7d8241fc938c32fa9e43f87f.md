Plan: add wasm/examples/fixture_results.rs (native program, uses the wasm package transport that calls the Rust core), wasm/tests/fixture_results.rs (includes the program by path), a docs/c-api.md section.
Each fixture row gives one R line, f64 precision; tolerance per row kind as in the Rust tests; exceptions const is empty.
cargo test --workspace in tools/gate.sh already runs the wasm package tests, so no gate step is added.
- 2026-12-23T11:34:50Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-e2ffe2ba7d8241fc938c32fa9e43f87f.md, wasm/examples/fixture_results.rs, wasm/tests/fixture_results.rs.
- 2026-12-23T11:36:21Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/c-api.md, docs/worker-notes/demand-e2ffe2ba7d8241fc938c32fa9e43f87f.md, wasm/examples/fixture_results.rs, wasm/tests/fixture_results.rs.
- 2026-12-23T11:37:21Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/c-api.md, docs/worker-notes/demand-e2ffe2ba7d8241fc938c32fa9e43f87f.md, wasm/examples/fixture_results.rs, wasm/tests/fixture_results.rs.
- 2026-12-23T11:38:22Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/c-api.md, docs/worker-notes/demand-e2ffe2ba7d8241fc938c32fa9e43f87f.md, wasm/examples/fixture_results.rs, wasm/tests/fixture_results.rs.
- 2026-12-23T11:39:22Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: docs/c-api.md, docs/worker-notes/demand-e2ffe2ba7d8241fc938c32fa9e43f87f.md, wasm/examples/fixture_results.rs, wasm/tests/fixture_results.rs.
