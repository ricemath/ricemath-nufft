KEY_TAIL: SVERIF-FIX-R2-1-RUST-PROOF
TITLE: Nufft SVERIF round 2: complete the Rust numerical proof
SIZE: m
DEPENDS_ON: none
TEXT: Close the Rust numerical part of F5: D1.9, D2.8, D2.9, D2.10, D2.14, D3.1, D3.2, D3.6, D3.8, D3.22, D4.11 and D4.15. There is no ignored F5 test to turn on. Add retained tests for the missing cases; do not describe partial coverage as complete. Generate fresh uncertainty and edge oracle values with mpmath. Each new test must run in less than 5 seconds, and all tests must run in less than 1 minute. Split expensive dimensions into separate tests.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each Rust public function and Plan1 method, when f32 and f64 calls compile, then the complete call matrix passes (tests/sverif.rs::public_precision_matrix).
2. Given every uncertainty entry point, when value bits and all three variance components are checked, then values match plain calls and variance matches fresh oracle sums; zero and doubled uncertainty include covariance (tests/sverif.rs::uncertainty_matrix).
3. Given line, grid and type 3 scratch sizes, when exact and one-short buffers are supplied, then exact sizes succeed and short sizes return the named error (tests/sverif.rs::scratch_size_matrix).
4. Given the twelve explicit line/grid float-input functions and signed infinities in all input classes, when called, then each invalid input returns the named variant without a panic (tests/sverif.rs::nonfinite_input_matrix).
5. Given subnormal inputs, f32 strengths near 1e20, single-exponential precision pairs and both sides of every geometry switch, when compared with the oracle or a justified direct sum, then the stated error bound holds or the specified overflow is returned (tests/sverif.rs::remaining_numeric_edges).

KEY_TAIL: SVERIF-FIX-R2-2-BINDING-PROOF
TITLE: Nufft SVERIF round 2: retain fresh binding and error evidence
SIZE: m
DEPENDS_ON: none
TEXT: Close the binding part of F5: D5.5, D5.7, D5.8, D5.11, D5.12 and D5.18. There is no ignored F5 test to turn on. Existing fixture replays are partial evidence for fresh-point requirements. Reuse generated oracle digits and retain native/wasm bit comparisons. Do not change a binding implementation in this row. Each new test must run in less than 5 seconds; tests must run in less than 1 minute.
Files it may change: capi/tests/exports.rs, capi/tests/example.c, wasm/tests/fixtures.mjs, wasm/tests/errors.mjs, wasm/tests/common.mjs, go/targets_test.go, go/cgo/nufftcgo_test.go, python/tests/test_errors_threads.py, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh generated points for both precisions, when C, wasm, Go and cgo replay them, then each result meets the oracle tolerance and the C/wasm Rust bit comparisons pass (capi/tests/exports.rs::fresh_points_match_rust, wasm/tests/fixtures.mjs, go/targets_test.go::TestFreshOracle, go/cgo/nufftcgo_test.go::TestFreshOracle).
2. Given the pure Go API and cgo wrappers, when names, precisions and errors are compared, then every expected wrapper is called and checked (go/cgo/nufftcgo_test.go::TestPublicPrecisionMatrix).
3. Given NaN, bad eps, short output, overflow and null-pointer probes where supported, when every binding runs the same cases, then a retained table checks error kind, name and reason, including wasm error bytes (capi/tests/exports.rs, wasm/tests/errors.mjs, go/cgo/nufftcgo_test.go, python/tests/test_errors_threads.py).

KEY_TAIL: SVERIF-FIX-R2-3-DOC-AND-TEST-AUDIT
TITLE: Nufft SVERIF round 2: close documentation and fixture audit gaps
SIZE: m
DEPENDS_ON: none
TEXT: Close the documentation and test-audit part of F5: D6.1 to D6.5, D6.8, D6.9, D7.4, D7.5, D7.6 and D7.9. There is no ignored F5 test to turn on. The two batch uncertainty functions have no direct doc example. The extreme-input checks currently accept any error. Regenerate fixtures into temporary storage without changing tests/fixtures or tools/oracle. Record missing batch-named fixture coverage honestly. Do not weaken tolerances to make a test pass. Tests must run in less than 1 minute.
Files it may change: src/plan.rs, src/line.rs, src/grid.rs, src/targets.rs, src/nudft.rs, src/uncertainty.rs, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/c-api.md, docs/go.md, go/README.md, wasm/js/README.md, tests/line.rs, tests/nufft_bench.rs, python/tests/test_wheel_contract.py.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given public doc comments, when each function is audited and doc tests run, then examples, angle units, mode/sign rules, f32 rules and output-on-error behavior are explicit where applicable (tests/sverif.rs::public_doc_contract, cargo test --doc).
2. Given the binding pages and a reproducible 20-sentence sample, when read, then supported calls and error mappings are stated and sampled sentences meet the stated length rule (tests/sverif.rs::binding_doc_contract).
3. Given temporary oracle regeneration, when compared with the committed fixtures, then numeric rows match and any metadata difference is explained; batch reuse is explicitly traced to oracle rows (tests/sverif.rs::fixture_oracle_contract).
4. Given spec validation tolerances and error tests, when audited, then every numeric bound is justified and every error case checks the intended variant and argument where applicable (tests/sverif.rs::finite_extreme_strengths_never_give_ok_with_nan and finite_extreme_strengths_never_give_ok_with_nan_f32).
5. Given the required timing and wheel checks, when the gate runs, then each check executes a positive number of tests without a silent skip and finishes under one minute (tests/line.rs, tests/nufft_bench.rs, python/tests/test_wheel_contract.py).

KEY_TAIL: SVERIF-FIX-R2-4-PERIODICITY-CLAIM
TITLE: Nufft SVERIF round 2: reconcile periodicity with input rounding
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F6 and D4.4. The ignored test to turn on is tests/sverif.rs::periodicity_preserves_output_bits. It fails for rounded points shifted by rounded 2 pi, while the tolerance test passes. Derive the error caused by representing shifted inputs. Keep exact bit claims only for input pairs for which that claim is justified. Document the distinction and replace the failing claim with a test of the justified contract. Do not alter library arithmetic to force unrelated floating-point inputs to have identical outputs. Each new test must run in less than 5 seconds, and tests must run in less than 1 minute.
Files it may change: tests/sverif.rs, docs/sverif/dod.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given rounded periodic input pairs, when tested against a bound that includes representation error, then the retained regression is enabled and passes without weakening the transform tolerance (tests/sverif.rs::periodicity_preserves_output_bits).
2. Given D4.4 and the regression, when read, then the statement distinguishes real periodicity, rounded input error and any justified exact-bit case (docs/sverif/dod.md, tests/sverif.rs::periodicity_gives_same_result).

KEY_TAIL: SVERIF-FIX-R2-5-MATLAB-TEST-RUNNER
TITLE: Nufft SVERIF round 2: run every MATLAB test after package installation
SIZE: m
DEPENDS_ON: none
TEXT: Close the MATLAB part of F5 and D7.6. There is no ignored Rust test to turn on. The gate reports test_replay and test_shapes missing after test_pkg, with 0 of 0 passed. run_tests accepts these empty results. Preserve the test path across the package test, and reject missing tests or empty discovery.
Files it may change: matlab/tests/run_tests.m, matlab/tests/test_pkg.m, matlab/tests/test_runner.m, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given test_pkg runs before the replay and shape tests, when the complete MATLAB runner executes, then test_replay and test_shapes each report a positive test count and no failures (matlab/tests/run_tests.m, matlab/tests/test_runner.m).
2. Given a missing test or empty discovery, when the runner totals the results, then it reports a positive failure count instead of accepting zero tests (matlab/tests/test_runner.m).
