KEY_TAIL: SVERIF-FIX-R3-1-RUST-PROOF
TITLE: Nufft SVERIF round 3: complete uncertainty and numeric edge proof
SIZE: m
DEPENDS_ON: none
TEXT: Close the numerical part of F5: D2.8, D2.9, D2.10, D3.8, D3.22, D4.11 and D4.15. No ignored test exists for these coverage gaps. Keep all 52 current SVERIF tests enabled. The call matrix proves calls compile and run; it does not prove bit equality or variance accuracy. Add oracle rows through the fresh generator. Do not type digits by hand. If a stricter check finds wrong code, retain the regression with an F5 reason and report the failure for a separate fix.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every uncertainty entry point, including both plan methods and both batches, when both precisions run, then each value matches the plain call bit for bit (tests/sverif.rs::uncertainty_matrix).
2. Given every uncertainty entry point, when all three variance components are compared with independent sums, then the spec-scaled bound holds and zero and doubled uncertainties include covariance (tests/sverif.rs::uncertainty_matrix).
3. Given ten fresh direct-uncertainty cases from the 40-digit oracle, when both signs are replayed, then values and all variance components meet the stated bound (tests/sverif.rs::fresh_direct_uncertainty).
4. Given f32 strengths near 1e20 and direct single-exponential precision pairs, when compared with independent references, then the transform meets its spec bound, or gives the named overflow, and the direct precision difference is within f32 roundoff (tests/sverif.rs::remaining_numeric_edges).
5. Given every kernel-width and grid-size threshold, when immediate neighbors in eps and mode count are checked, then both sides meet the unchanged spec bound (tests/sverif.rs::remaining_numeric_edges).

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-PROOF
TITLE: Nufft SVERIF round 3: complete binding bit and error evidence
SIZE: m
DEPENDS_ON: none
TEXT: Close the binding part of F5: D5.5, D5.7, D5.8, D5.11 and D5.18. There is no ignored test to turn on. Retain the existing fresh replay and exact error tables. Add the missing native Overflow, short-output and error-byte evidence. A wrapper rejecting a size before the native call does not prove the native Overflow mapping. Test each surface's supported public route and state any unavailable probe. Keep generated digits independent of the crate.
Files it may change: capi/tests/exports.rs, wasm/tests/fixtures.mjs, wasm/tests/errors.mjs, wasm/tests/common.mjs, go/targets_test.go, go/cgo/nufftcgo_test.go, python/tests/test_errors_threads.py, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given C, wasm and cgo fixture and fresh rows in both precisions, when replayed at the route tolerance, then outputs meet the bound and C and wasm keep their native Rust bit comparisons (capi/tests/exports.rs::fresh_points_match_rust; wasm/tests/fixtures.mjs; go/cgo/nufftcgo_test.go::TestFreshOracle).
2. Given pure Go and native Rust outputs for identical represented inputs, when fixture and fresh rows run in both precisions, then every required component has equal bits (go/targets_test.go::TestFreshOracle; go/cgo/nufftcgo_test.go::TestFreshOracle).
3. Given InvalidInput, Length and native Overflow probes, when wasm error bytes are decoded, then kind, name and reason equal the native reference text (wasm/tests/errors.mjs).
4. Given NaN, bad eps, short output and native overflow probes, when C, wasm, pure Go, cgo and Python run equivalent cases, then the retained table proves their mapped kinds and applicable names and reasons (capi/tests/exports.rs::error_table_has_kind_name_and_reason; wasm/tests/errors.mjs; go/cgo/nufftcgo_test.go::TestErrorTableKindNameReason; python/tests/test_errors_threads.py::Errors.test_retained_probe_table).

KEY_TAIL: SVERIF-FIX-R3-3-DOC-PROOF
TITLE: Nufft SVERIF round 3: finish the public item contract audit
SIZE: m
DEPENDS_ON: none
TEXT: Close D6.1 in F5. There is no ignored test to turn on. public_doc_contract checks 31 functions for selected words, examples and errors. Audit every public re-exported item for applicable units, ranges, citations and precision rules. Keep unread and missing citation limits explicit. Use only permitted sources already read; do not add an unsupported citation or paid standard.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public re-exported item, when its contract and bibliography entry are read, then a retained per-item audit names the applicable units, range, precision rule and read citation or explicit missing-source reason (tests/sverif.rs::public_doc_contract).
2. Given the complete public-item audit, when Rust documentation and examples run, then missing-doc warnings are errors and every current example still passes (tests/sverif.rs::public_doc_contract; cargo test --offline --doc).

KEY_TAIL: SVERIF-FIX-R3-4-TEST-AUDIT
TITLE: Nufft SVERIF round 3: resolve remaining fixture and test contract gaps
SIZE: m
DEPENDS_ON: none
TEXT: Close D7.4, D7.5, D7.6 and D7.9 in F5. There is no ignored regression to turn on. Keep the repaired MATLAB runner and explicit timing commands. The unchanged fixture generator has zero batch-named rows. Establish whether existing line rows fully satisfy each batch spec fixture mapping, with an explicit trace rather than renaming data. Do not change protected fixture values or the oracle. If a literal requirement still needs a fixture-generator row, report that limit for an owner-scoped continuation. Audit actual test bounds and exact errors without widening tolerances.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, tests/line.rs, tests/grid.rs, tests/plan.rs, tests/targets.rs, wasm/tests/fixtures.mjs, go/cgo/nufftcgo_test.go.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the batch spec fixture mappings and all fixture function names, when the retained batch trace is audited, then each batch value and uncertainty requirement has independent oracle evidence or a precisely named unresolved fixture gap (tests/sverif.rs::fixture_oracle_contract; tests/sverif.rs::batch_oracle_reuse).
2. Given every numeric assertion in the audited suites, when its bound is compared with the spec, then each transform check uses the spec scale and tolerance and each property bound has a separate derivation (tests/sverif.rs::fixture_oracle_contract; tests/sverif.rs::uncertainty_matrix; wasm/tests/fixtures.mjs).
3. Given every error assertion in the audited suites, when invalid inputs run, then the intended variant and argument or function name are asserted, including the f32 extreme case (tests/sverif.rs::remaining_numeric_edges; tests/line.rs; tests/grid.rs).
4. Given the complete gate, when required timing, wheel and MATLAB tests execute, then each reports a positive test count, each new test runs under one minute and no required check silently skips (tests/sverif.rs::fixture_oracle_contract; tools/gate.sh output).
