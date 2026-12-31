KEY_TAIL: SVERIF-FIX-R4-1-GO-OVERFLOW-AND-BITS
TITLE: Nufft SVERIF round 4: repair Go direct overflow and prove native bits
SIZE: m
DEPENDS_ON: none
TEXT: Close F8, D5.10, D5.11 and the Go overflow part of D5.18. Turn on tests/sverif.rs::pure_go_direct_overflow_is_named after the implementation repair. Pure Go currently returns nil with an infinite result for two finite maximum strengths at zero. Native Rust returns Overflow naming nudft1_direct. The retained Go/cgo line fixture test also reports f64 bit differences. Start with failing Go regressions. Trace the differences before changing arithmetic. Keep the current spec and native Rust behavior. If completing all precision paths exceeds the writing budget, leave a dependent continuation with the exact remaining calls.
Files it may change: go/nudft.go, go/float.go, go/complex.go, go/nudft_test.go, go/targets_test.go, go/cgo/nufftcgo_test.go, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given two maximum finite strengths at zero, when pure Go and cgo run the direct sum in both precisions and signs, then each returns Overflow naming nudft1_direct and the retained regression is enabled (go/nudft_test.go; tests/sverif.rs::pure_go_direct_overflow_is_named).
2. Given ordinary finite direct sums and invalid inputs, when the regression suite runs, then valid results retain their required bits and invalid inputs retain their exact variant and name (go/nudft_test.go).
3. Given identical represented line fixtures and fresh points, when pure Go and cgo compare both precisions, then every required component has equal native bits and meets the route tolerance (go/cgo/nufftcgo_test.go::TestCgoAgreesWithGoOnTheLineFixtures; TestFreshOracle).

KEY_TAIL: SVERIF-FIX-R4-2-BINDING-ROUTE-PROOF
TITLE: Nufft SVERIF round 4: tighten binding replay and equivalent error probes
SIZE: m
DEPENDS_ON: none
TEXT: Close the binding part of F5: D5.5, D5.8 and the equivalent short-output part of D5.18. No ignored test belongs to these coverage gaps. Keep D5.7 closed with the native error-byte decoding checks. C fresh rows still allow 10*eps, wasm fixtures 12*eps, and cgo fresh rows 10*eps. Use the route bound and the existing oracle rows. Keep native bit assertions. Add equivalent length probes at the native boundary when a public wrapper allocates output itself. Keep the Go overflow defect in F8 separate from this tests-only row.
Files it may change: capi/tests/exports.rs, wasm/tests/fixtures.mjs, wasm/tests/errors.mjs, wasm/tests/common.mjs, go/cgo/nufftcgo_test.go, python/tests/test_errors_threads.py, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given C and wasm fixture and fresh rows, when both precisions replay them, then the route bound holds and exact native Rust bit comparisons remain (capi/tests/exports.rs::fresh_points_match_rust; wasm/tests/fixtures.mjs).
2. Given cgo fresh rows, when both precisions replay them, then every component meets eps times the stated oracle scale (go/cgo/nufftcgo_test.go::TestFreshOracle).
3. Given equivalent short-output and invalid-input probes at each available boundary, when the mapped errors are compared, then kind, applicable name and reason agree across C, wasm, pure Go, cgo and Python; native overflow remains linked to F8 until repaired (capi/tests/exports.rs; wasm/tests/errors.mjs; go/cgo/nufftcgo_test.go; python/tests/test_errors_threads.py).

KEY_TAIL: SVERIF-FIX-R4-3-LINE-AND-BATCH-AUDIT
TITLE: Nufft SVERIF round 4: finish line uncertainty and batch proof
SIZE: m
DEPENDS_ON: none
TEXT: Close the line and plan part of F5, D7.4 and D7.5. No ignored test exists for these evidence gaps. Keep the passing round 3 uncertainty matrix and all direct-oracle cases. Audit the 10*eps line, plan and variance assertions. Give each property bound a derivation from the defining sum. Trace all batch value and uncertainty requirements to independent existing oracle material. The batch specs say fixture: none and the generator has zero batch-named rows. Keep this literal D7.4 gap explicit unless the existing mappings prove the requirement; do not relabel missing evidence as a pass. This row cannot edit fixtures, the oracle or the task plan.
Files it may change: tests/line.rs, tests/plan.rs, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given line and plan fixture replays, when their bounds are audited and run, then each transform uses eps times its stated scale and each wider property bound has a retained derivation (tests/line.rs::fixtures_f64_and_f32; tests/plan.rs::fixtures_f64_and_f32).
2. Given all uncertainty entry points, when independent sums and fresh rows run, then all three variance components meet the stated bound and value bits remain equal to plain calls (tests/sverif.rs::uncertainty_matrix; fresh_direct_uncertainty).
3. Given both batch specs and existing oracle rows, when every batch value and uncertainty requirement is traced, then each has independent evidence or a precisely named unresolved fixture gap (tests/sverif.rs::batch_oracle_reuse; fixture_oracle_contract).

KEY_TAIL: SVERIF-FIX-R4-4-GRID-AND-TARGET-AUDIT
TITLE: Nufft SVERIF round 4: finish grid and target assertion proof
SIZE: m
DEPENDS_ON: none
TEXT: Close the grid and target part of F5, D7.5 and D7.9. No ignored test exists for these audit gaps. The module fixtures still use 10*eps and the grid extreme-size checks match Overflow without its function field. Keep all oracle inputs unchanged. Tighten single-transform bounds to the spec scale and derive separate bounds for compound properties. Assert the complete relevant error variant and its argument or function name. A failure that shows an implementation defect needs a separate fix row; do not widen a bound to hide it.
Files it may change: tests/grid.rs, tests/targets.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given grid and type 3 fixture rows, when both precisions replay every dimension, then single-transform checks use eps times the stated scale (tests/grid.rs::fixtures_f64_and_f32; tests/targets.rs::fixtures_1d; fixtures_2d; fixtures_3d).
2. Given compound grid and target properties, when their numeric assertions are audited, then each retained wider bound has a derivation from the defining sums (tests/grid.rs; tests/targets.rs).
3. Given invalid shapes and extreme scratch lengths, when the errors run, then each assertion names the variant and argument or function field, including both grid Overflow probes (tests/grid.rs::empty_points_and_large_finite_positions; tests/targets.rs::input_errors_and_unchanged_buffers).

STATUS (repair evidence)

The task blocks above retain their original criteria. This section records their disposition.
No grade is assigned here. See docs/sverif/repair-evidence.md for commands and limits.

- F8 / D5.10: repaired. `go test ./ -run TestNudft1DirectOverflowIsNamed` checks both precisions, signs and overflowing components. `tests/sverif.rs::pure_go_direct_overflow_is_named` is enabled.
- Retained package-test finding: repaired. `tests/sverif.rs::pure_go_direct_overflow_is_named` checks named native overflow in both signs and components in every build. It runs the Go public-call probe in the checkout. The Rust-only archive excludes Go sources and does not require its toolchain. The isolated crate-package test step checks this boundary. See repair-evidence.md for the failing reproduction and repaired run.
- F8 / D5.11: cannot close exact Go/Rust bit parity with the present arithmetic. `TestCgoAgreesWithGoOnTheLineFixtures` reproduces unequal f64 bits. Go uses its standard math package; Rust uses libm. The Go contract requires standard-library-only code. Numeric route checks now use eps times the oracle scale. Equal f32 bits in these rows do not prove general bit parity.
- F5 / D5.5: repaired for the line fixture and fresh rows in both precisions. `capi/tests/exports.rs::fresh_points_match_rust` checks the oracle route bound and exact native bits. This is not a full all-export matrix.
- F5 / D5.8: repaired. `node wasm/tests/fixtures.mjs` checks all transform fixture rows and fresh line rows at the route bound, with exact native bit comparisons.
- F5 / D5.18: repaired for native Go/cgo overflow parity and Python short variance output. C and cgo retain short variance probes. `wasm/tests/errors.mjs` checks native error decoding and short strengths. A short output buffer cannot be supplied to the wasm interface: it allocates output itself. Python public calls also allocate output; the new test calls its native boundary. These interface limits prevent a literal public short-output matrix.
- F5 / D7.4: cannot close the literal batch-named values.tsv requirement with the current fixture set. Both batch specs explicitly say `fixture: none`. `fixture_oracle_contract` proves 128 generated rows and zero batch-named rows. `batch_oracle_reuse` checks two vectors against line oracle rows. `uncertainty_matrix` checks both batch uncertainty forms against independent sums. None of these is claimed to be a batch-named fixture row.
- F5 / D7.5: repaired for the named line, plan, grid, target, C, wasm, cgo and SVERIF replay bounds. They now use eps times scale, including the retained variance matrix. `tests/line.rs::random_sizes_and_every_tolerance` uses an f64 reference on represented inputs to avoid adding f32 reference-sum rounding. A whole-repository assertion audit is not proved by these focused checks.
- F5 / D7.9: repaired for both retained grid Overflow assertions. `tests/grid.rs::empty_points_and_large_finite_positions` names nufft_grid_scratch_len. The module error tests pass. A whole-repository assertion audit is not claimed.
- D7.6: no ignored defect regression remains in SVERIF. Its 54 tests run with zero ignored. The two line timing tests retain their reason strings and run explicitly in release mode. Both pass explicitly in release mode: `mw-test --full --release tests/line.rs::measure_million_points -- --ignored` (2 passed). Their gate execution belongs to factory validation.
- D7.10: cannot close in this session. The owner forbids the whole gate here. The factory must run tools/gate.sh and observe exit 0 and final line GATE GREEN.
- Route X / upstream-source SKIPPED: cannot close offline with the permitted local sources. PROVENANCE.md records no upstream code read. The oracle and property routes run; no upstream result is invented.
