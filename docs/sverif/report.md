# SVERIF recheck 1 report with periodicity correction

This report also holds the round 2 documentation and fixture audit.

Base: bc26d87b15b964633ef2646bb517892454a4f496. Date: 2026-12-27. Statements: docs/sverif/dod.md.

## Round 2 audit

This audit uses base d813358e0ac10aa9ef74e19d579a8da4ba7532ea.
The earlier recheck below remains historical evidence.

## Method

- Recheck of F1 to F5 and every former `no` or `SKIPPED` statement. Earlier `yes` entries retain their original evidence unless updated below.
- `python3 -I -c 'import mpmath; print(mpmath.__version__)'` prints `1.3.0`. The fallback interpreter is not needed. `python3 -I tools/sverif/fresh_points.py` succeeds with the local oracle module at 40 digits. No upstream source is read.
- Earlier recheck: `cargo test --offline --test sverif` passed 42 tests with one F6 ignore. The periodicity correction enables that regression. Current results are recorded below.
- Before correction, `cargo test --offline --locked --test sverif periodicity_preserves_output_bits -- --ignored --exact` fails: 0 passed, 1 failed in 0.00 seconds. The test assumed identical bits for rounded shifts.
- The full gate retry exits 0 and ends with GATE GREEN. It passes workspace tests, 24 Rust doc examples, six wasm doc examples and 123 packaged-crate tests. The skip and missing-test limits remain in F5; a green gate does not close them.
- Grades: Rust B; C B; wasm B; Go pure B; Go cgo B; Python B. MATLAB B for the observed runner gap. F5 leaves proof gaps in each reviewed surface. The overall grade is B, the lowest grade of the open findings.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `grep -L "status: implemented" spec/*.yaml` prints nothing; 15 files |
| D1.2 | yes | `grep -rnE "todo!|unimplemented!|unreachable!|panic!" src capi go wasm python`: no hit in src; two `panic!` in capi/tests helpers only |
| D1.3 | yes | src/nudft.rs:65,157 and src/line.rs:461 `pub fn` |
| D1.4 | yes | src/line.rs:73,299,394,560,671 |
| D1.5 | yes | src/grid.rs:120,556,624,695,755,816,884,955,1015 |
| D1.6 | yes | src/targets.rs:272,471,655, generic over `const D`; fresh tests call D=1,2,3 |
| D1.7 | yes | src/plan.rs:11,72,105,147,200,244,287,382,446,511,574 |
| D1.8 | yes | src/lib.rs:30-34 `pub use`; `complex_new` of the spec is `Complex::new` |
| D1.9 | SKIPPED | Existing generic fixture tests compile both precisions for transforms. No complete Rust public-function call matrix was found (including all Plan1 methods). F5 remains open. |
| D1.10 | yes | `GridStdDev`, `BatchSetup`, `Memory` are named in spec/nufft1_2d.yaml and spec/nufft1_batch.yaml |
| D1.11 | yes | PLAN.md "Upstream calls that are out of scope" excludes type 3 batches, spreading-only calls, extra plans and the guru interface. Route X remains unavailable. |
| D1.12 | yes | Cargo.toml `[dependencies]` is `libm = "0.2"`; src/lib.rs:16 `#![no_std]`, :17 `#![forbid(unsafe_code)]` |
| D1.13 | yes | `python3 -I tools/bibliography.py --check` prints `bibliography: ok`. |
| D2.1 | yes | tests/sverif.rs fresh_t1_1d_f64/f32 against the oracle (not the direct sum): pass |
| D2.2 | yes | tests/sverif.rs fresh_t2_1d_f64/f32: pass |
| D2.3 | yes | tests/sverif.rs fresh_t1_2d, t2_2d, t1_3d, t2_3d, f64 and f32: pass; odd and even axes |
| D2.4 | yes | tests/sverif.rs fresh_t3_1d, t3_2d, t3_3d, f64 and f32: pass; coordinates not reduced |
| D2.5 | yes | tests/sverif.rs::eps_table_f64_and_f32 passes for all eight requested eps values, using the L1 strength scale. |
| D2.6 | yes | tests/sverif.rs::batch_equals_single_calls_and_edges and batch2_equals_single_calls pass. |
| D2.7 | yes | tests/sverif.rs::plan_matches_single_calls_and_is_deterministic passes for execute1 and execute2. |
| D2.8 | SKIPPED | Line and grid tests compare value bits; plan tests use PartialEq. A complete bit-level assertion for every uncertainty entry point is not established. F5 remains open. |
| D2.9 | SKIPPED | Existing line, grid, target and batch variance tests run. Complete coverage of every public uncertainty form, including plan execution, remains unproved. F5 remains open. |
| D2.10 | SKIPPED | The fresh generator has transform and polar rows, but no fresh nudft1_direct_u variance rows. mpmath is available; missing data coverage remains. F5 remains open. |
| D2.11 | yes | tests/sverif.rs fresh_polar_f64/f32: 7 points, pass |
| D2.12 | yes | tests/plan.rs::fixtures_f64_and_f32 and property_sizes_batches_and_type2 check Rising and Fft against the mode permutation. |
| D2.13 | yes | fresh rows use both signs and match the oracle |
| D2.14 | SKIPPED | Fresh replays use exact scratch sizes for ordinary transforms. No full exact-size/one-short matrix for line, grid and type 3 was found. F5 remains open. |
| D3.1 | SKIPPED | F3 closed: direct_sum_never_gives_ok_with_nan passes. nan_in_values_is_invalid_input covers six plain transforms. The full twelve-function NaN matrix is not established; F5. |
| D3.2 | SKIPPED | Existing module error tests run, but no complete signed-infinity matrix across points, strengths, std_dev and targets is established. F5 remains open. |
| D3.3 | yes | tests/sverif.rs eps_edges: f64 1e-12 and 0.1 accepted; next_down, next_up, NaN, inf, 0, negative give `InvalidInput` naming `eps` |
| D3.4 | yes | tests/sverif.rs eps_edges: f32 1e-6 is `InvalidInput` naming `eps`; f64 accepts it |
| D3.5 | yes | tests/sverif.rs::very_large_point_matches_direct_sum passes; tests/line.rs::empty_inputs_periodic_points_and_extreme_finite_points and tests/grid.rs::empty_points_and_large_finite_positions cover extreme positions. |
| D3.6 | SKIPPED | The local oracle loads, but fresh_points.py has no subnormal cases. The earlier scratch probe is not retained. F5 remains open. |
| D3.7 | yes | tests/sverif.rs::finite_extreme_strengths_never_give_ok_with_nan and finite_extreme_strengths_never_give_ok_with_nan_f32 pass. |
| D3.8 | SKIPPED | No retained f32 near-1e20 versus f64 comparison is present in tests/sverif.rs or the fresh oracle rows. F5 remains open. |
| D3.9 | yes | probe: phase of 1e300 x 1e300 gives `InvalidInput` naming `targets` |
| D3.10 | yes | probe: no points gives all zero; empty `out` gives `InvalidInput` naming `out` |
| D3.11 | yes | probe: `nufft_scratch_len(1<<32, 1e-6)` is `Overflow` |
| D3.12 | yes | tests/sverif.rs length_and_overflow_variants: zero axis `InvalidInput`; probe: `[1<<20;3]` is `Overflow`, `[1,1]` works |
| D3.13 | yes | tests/sverif.rs nan_and_inf_points_are_invalid_input |
| D3.14 | yes | tests/sverif.rs length_and_overflow_variants (short scratch gives `Length`) |
| D3.15 | yes | probe: `nufft_grid_scratch_len([1<<20;3])` gives `Overflow` |
| D3.16 | yes | src/error.rs::Error has InvalidInput, Length and Overflow only. PLAN.md states that Error::Write is removed. |
| D3.17 | yes | probe: NaN point, `out` marker unchanged after the error |
| D3.18 | yes | tests/sverif.rs::std_dev_edges_and_scaling passes: negative, NaN, inf, wrong length and zero. |
| D3.19 | yes | tests/sverif.rs polar_edges: pass |
| D3.20 | yes | tests/sverif.rs::batch_equals_single_calls_and_edges passes: zero count, short output and count one. |
| D3.21 | yes | probe: `execute1` before `set_points` gives `Length` naming `strengths`, no panic |
| D3.22 | SKIPPED | Existing eps-table and power-of-two tests pass. They do not sample both immediate sides of every geometry threshold. F5 remains open. |
| D3.23 | yes | fresh rows with 1, 2, 5, 16, 33, 63, 64, 65 modes: pass |
| D4.1 | yes | tests/sverif.rs::transform_properties passes: complex and real coefficients. |
| D4.2 | yes | tests/sverif.rs::transform_properties passes: opposite-sign adjoint inner products. |
| D4.3 | yes | tests/sverif.rs::transform_properties passes: shifted points and rotated modes. |
| D4.4 | yes | F6 closed by the corrected contract. Both enabled periodicity tests pass. Rounded inputs use the derived representation bound; the bit check uses equal reduced coordinate bits. See the derivation in docs/sverif/dod.md. |
| D4.5 | yes | tests/sverif.rs point_at_zero_gives_strength_in_every_mode: pass |
| D4.6 | yes | tests/sverif.rs::transform_properties passes: zero mode equals the strength sum. |
| D4.7 | yes | tests/sverif.rs::transform_properties passes: reversed points and strengths. |
| D4.8 | yes | tests/sverif.rs::plan_matches_single_calls_and_is_deterministic passes: repeated execute1 and execute2 have identical bits. |
| D4.9 | yes | `node wasm/tests/fixtures.mjs`: 456 native Rust bit comparisons PASS, 228 fixture cases PASS on the wasm target. |
| D4.10 | yes | tests/sverif.rs::error_is_monotone_in_eps passes at five eps values for its fixed sample. |
| D4.11 | SKIPPED | std_dev_edges_and_scaling passes for zero and doubled re/im variances. The test does not assert quadrupled covariance; F5. |
| D4.12 | yes | tests/sverif.rs::u_forms_keep_bits_and_match_direct_variance passes the positive semi-definite inequality for every tested output. |
| D4.13 | yes | tests/line.rs::uncertainties_match_squares_and_values_match_bits and position_derivatives_match_fixed_seed_monte_carlo; grid, targets and plan suites also have fixed-seed Monte Carlo tests. |
| D4.14 | yes | tests/sverif.rs::polar_properties passes: amplitude, phase interval and positive scaling. |
| D4.15 | SKIPPED | direct_sums_agree_with_each_other_for_one_point exercises f64 only and checks a sum. It does not prove the requested f32/f64 single-exponential comparison. F5 remains open. |
| D5.1 | yes | capi/include/ricemath_nufft.h exposes 32 base functions and their f32 forms. PLAN.md explicitly excludes a C Plan1 object. |
| D5.2 | yes | capi/src/support.rs constants and detail match: OK=0, InvalidInput=1, Length=2, Overflow=3, Null=4, Internal=5. Rust Write was removed. |
| D5.3 | yes | capi/tests/exports.rs::null_pointer_and_bad_std_dev_give_status_and_leave_outputs and f32_and_uncertainty_functions_match_rust exercise null inputs and optional error detail. |
| D5.4 | yes | capi/tests/exports.rs::fixtures_replay_with_the_same_bits and f32_and_uncertainty_functions_match_rust pass for f64 line calls and an f32 uncertainty call. No claim of a complete all-export bit matrix. |
| D5.5 | SKIPPED | The C example calls every f32 export, and export tests replay line fixtures. No complete fresh-oracle C replay was found. F5 remains open. Round 2 adds `fresh_points_match_rust` in capi/tests/exports.rs: the fresh 1D type 1 and type 2 rows, both precisions, C bits equal Rust bits and within 10*eps*scale of the oracle. 2D, 3D and type 3 fresh rows are not replayed through C. |
| D5.6 | yes | Function coverage reports wasm: 64/64. `tsc --strict --noEmit --target es2022 --module nodenext wasm/tests/types.ts` exits 0. |
| D5.7 | SKIPPED | `node wasm/tests/errors.mjs`: Argument errors and buffer release: PASS. Complete kind/name/reason and error-byte comparisons for every variant remain unproved. F5 remains open. Round 2 adds a retained table in wasm/tests/errors.mjs (NaN, bad eps in both precisions, short strengths, overflow) that checks kind, name and reason text. |
| D5.8 | SKIPPED | `node wasm/tests/fixtures.mjs`: 456 native bit comparisons and 228 fixture cases PASS. A fresh-oracle point through wasm is still absent. F5 remains open. Round 2 adds the fresh 1D rows in both precisions to wasm/tests/fixtures.mjs, with oracle tolerance and native bit comparison. 2D, 3D and type 3 fresh rows are not replayed. |
| D5.9 | yes | `grep -n "^func [A-Z]" go/*.go`: all names present |
| D5.10 | yes | go/errors.go defines InvalidInputError, LengthError and OverflowError with Name/Reason or Function. go/nufft_test.go::TestErrors exercises the error types. Extra WriteError remains in Go. |
| D5.11 | SKIPPED | `CGO_ENABLED=1 go test -count=1 ./...` passes pure Go and cgo fixtures. Complete Rust-bit comparison and a fresh oracle point in Go remain unproved. F5 remains open. Round 2 adds `TestFreshOracle` in go/targets_test.go and go/cgo/nufftcgo_test.go for the fresh 1D rows in both precisions. 2D, 3D and type 3 fresh rows are not replayed. |
| D5.12 | SKIPPED | Function coverage reports Go 64/64, but does not establish a name-by-name pure/cgo precision and error comparison. Existing cgo tests cover fixtures; F5. Round 2 adds `TestPublicPrecisionMatrix`: each cgo wrapper has a float64/float32 pair, a pure Go function of the same name, and a call in the tests; `TestErrorTableKindNameReason` compares error kind, name and text. |
| D5.13 | yes | The gate Go race tests pass: pure Go in 114.583s and cgo in 45.610s. The cgo suite compares line, grid, type 3, polar and batch fixtures. |
| D5.14 | yes | `grep -n "^def \|^class " python/pyrmathnufft/_api.py`: all names present |
| D5.15 | yes | python/pyrmathnufft/_api.py::_KINDS maps codes 1 to 5; _call reads name, reason and lengths. NufftOverflowError inherits OverflowError. |
| D5.16 | yes | Gate Python discovery: 23 tests in 3.735s, OK (skipped=1). Installed-wheel discovery: 23 tests in 3.433s, OK (skipped=1). The skips are nested wheel-build checks; fixture replays pass for both precisions. |
| D5.17 | yes | `ls`: capi, wasm, go, go/cgo, python present; pyo3 and SIMD absent, not findings |
| D5.18 | SKIPPED | Each binding has error tests; a common five-probe table across all five surfaces is not retained. F5 remains open. Round 2 adds probe tables in capi/tests/exports.rs, wasm/tests/errors.mjs, go/cgo/nufftcgo_test.go and python/tests/test_errors_threads.py. The Python table was not run here: the extension is not built on this machine. |
| D5.19 | yes | `grep -niE later PLAN.md` prints nothing |
| D6.1 | SKIPPED | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --workspace --no-deps` exits 0. Units, ranges, citations and f32 rules still need a complete per-item audit; F5. |
| D6.2 | no | F5: doc tests run, but src/plan.rs::nufft1_batch_u and nufft2_batch_u doc comments contain no example block. |
| D6.3 | SKIPPED | src/line.rs scratch-length docs state f32 limits. The explicit coefficient-rounding rule is not present in every public function comment. F5 remains open. |
| D6.4 | SKIPPED | Transform docs describe conventions. A per-function audit of units, mode order and sign for all exports remains incomplete. F5 remains open. |
| D6.5 | SKIPPED | Existing error tests preserve outputs for validation errors. A per-function doc audit, including late overflow errors, remains incomplete. F5 remains open. |
| D6.6 | yes | `grep -rnE "/home|/data|dev-0" src docs README.md` finds only the statement text of docs/sverif/dod.md |
| D6.7 | yes | `python3 -I tools/bibliography.py --check`: bibliography: ok; the register checks open citation reasons. |
| D6.8 | SKIPPED | The binding pages exist and coverage checks pass. Error-mapping text in every named page has not been fully audited. F5 remains open. |
| D6.9 | SKIPPED | No repeatable 20-sentence sample or ASD-STE100 evidence was retained by the fix rows. F5 remains open. |
| D7.1 | yes | Loaded tools/oracle/gen_fixtures.py with OUT redirected into target/sverif-tmp; main regenerated 128 rows. Both full bytes and numeric rows equal values.tsv. `python3 -I tools/check_fixtures.py`: fixtures: OK. |
| D7.2 | yes | `grep -n "ricemath\|subprocess" tools/oracle/gen_fixtures.py` prints nothing |
| D7.3 | yes | tools/oracle/gen_fixtures.py:37 `mp.mp.dps = 40` |
| D7.4 | SKIPPED | The function-column scan finds polar, type1_1d_u and types 1/2/3 in all dimensions, but no batch-named oracle row. tests/plan.rs reuses line fixtures; literal coverage remains unresolved in F5. |
| D7.5 | SKIPPED | The recheck reads 10*eps in tests/sverif.rs and 12*eps in wasm fixture tests. No complete comparison against every spec validation tolerance is established. F5 remains open. |
| D7.6 | no | F5: all Rust ignores have reasons. The gate skips two timing tests in tests/line.rs and tests/nufft_bench.rs::nufft1_time. The F6 regression is now enabled. Python wheel tests can also skip missing build tools. Both gate runs report missing MATLAB test_replay and test_shapes with 0 of 0 passed. The literal no-skipped-tests clause is not met. |
| D7.7 | yes | Read every tests/file.rs::test reference in spec/*.yaml: all 19 references resolve to a function in the named file. |
| D7.8 | yes | tests/line.rs::fast_transforms_match_direct_sums uses crate direct sums; tests/nudft.rs::the_direct_sums_replay_the_fixtures checks the direct sum against oracle rows. |
| D7.9 | no | F5: tests/sverif.rs::finite_extreme_strengths_never_give_ok_with_nan accepts any error via is_err(), without an error variant or argument assertion. |
| D7.10 | yes | `XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` exits 0; its last line is GATE GREEN. TMPDIR stays in the environment temporary directory. |

Retried proof gaps: the retained tests and documents still leave the limits below. An available tool alone does not prove a statement.

| statements | retained evidence and remaining limit |
|---|---|
| D1.9, D2.8, D2.9 | Generic fixture replays and tests/plan.rs cover both precisions and uncertainty calls. Plan uncertainty comparisons use equality rather than a complete bit matrix. |
| D2.10, D3.6, D3.8 | tools/sverif/fresh_points.py defines line/grid, type 3 and polar rows. It has no fresh direct-uncertainty, subnormal or near-1e20 precision-pair rows. |
| D2.14, D3.1, D3.2 | Module error tests and tests/sverif.rs::nan_in_values_is_invalid_input give partial coverage. The latter calls six plain transforms, not the required twelve-function matrix. |
| D5.5, D5.8, D5.11 | C, wasm and Go fixture replays use tests/fixtures/values.tsv. They do not replay tests/sverif/generated/fresh_points.tsv. |
| D5.7, D5.12, D5.18 | wasm/tests/errors.mjs checks argument, nonempty kind/reason and released storage. Go cgo tests compare fixture values. Neither establishes the complete requested error/API matrix across surfaces. |
| D6.1, D6.3, D6.4, D6.5 | Missing-docs compilation passes again. This checks comment presence, not every required unit, range, precision rule or output-on-error statement. |
| D6.8, D6.9 | Page coverage checks API names. It does not prove every error mapping or a repeatable 20-sentence language sample. |
| D7.4, D7.5 | The oracle generator defines no batch-named row. wasm/tests/fixtures.mjs uses 12*eps and the Rust fresh replay uses 10*eps; a complete spec-bound audit is still missing. |
| D7.6, D7.9 | The F6 test is now enabled. python/tests/test_wheel_contract.py can skip an unavailable wheel build. The extreme-strength regressions still accept any error with is_err(). MATLAB run_tests accepts missing test_replay and test_shapes with 0 of 0 passed. |

## Findings

- F1 (closed; former grade C, D3.7): both finite-extreme-strength regression tests pass with no ignore. No `Ok` with non-finite output in these cases.
- F2 (closed; former grade C, D3.5): `very_large_point_matches_direct_sum` passes for 1e300 and four modes.
- F3 (closed; former grade C, D3.1, D3.5): `direct_sum_never_gives_ok_with_nan` passes for f64::MAX. D3.1 still needs the full NaN matrix under F5.
- F4 (closed; former grade B, D1.11, D3.16, D5.1): PLAN.md lists excluded upstream calls and the C Plan1 limit. src/error.rs has no Write variant. Function coverage reports 64 C functions.
- F5 (open, grade B): the remaining SKIPPED statements have partial evidence only. D6.2, D7.6 and D7.9 are no with concrete evidence. The MATLAB runner also accepts missing replay and shape tests as 0 of 0 passed. Follow-ups 1, 2, 3 and 5 cover the remaining proof and test gaps. mpmath and the oracle import work.
- F6 (closed, D4.4): rounded periodic inputs need not have identical output bits. The pre-correction explicit run reproduces the failure. D4.4 now separates real periodicity, representation error and a sufficient condition for exact bits. The enabled `periodicity_preserves_output_bits` retains the rounded-input check with the derived bound, then checks exact bits for distinct inputs with identical remainder bits. `periodicity_gives_same_result` covers both precisions. There is no library arithmetic change.

- F7 (closed; former grade B, D7.10): the package check passes 123 tests with the environment temporary directory. The full gate exits 0 and ends with GATE GREEN. The earlier package failure came from placing TMPDIR inside the repository. No gate repair is needed.

## Tools and checks

- Upstream source for route X is still absent. PROVENANCE.md lists methods as `read: none`. No download is attempted in this offline row. Oracle and property routes remain available.
- `cargo public-api` is not needed for the retained tests or bibliography check. Complete API precision coverage remains an explicit F5 gap.
- Successful command: `XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`, with the TMPDIR of the environment. Exit 0; final line GATE GREEN; package tests passed: 123. The first run stops at a read-only Go staticcheck cache. A writable cache resolves that environment error without a gate or configuration-file change.
- Protected-path comparison: the assigned base is bc26d87b15b964633ef2646bb517892454a4f496. At session start, commit 982e6c73401f77df58849f199a3d745306a8edc2 already includes dependency changes in src/line.rs, src/nudft.rs and tests/line.rs. This recheck preserves those changes and edits none of the protected paths. The literal no-change comparison with the assigned base is therefore not met.
- This attempt changes no library, gate, manifest, tests/fixtures, oracle or task-plan file. The fresh-point data differ from the assigned base only in the generated header date.

## Ignored tests

No test in `tests/sverif.rs` is ignored after the periodicity correction.
F5 is an evidence gap and has no ignored regression. F7 is closed by the package check and has no ignored Rust regression. F1 to F4 have no remaining ignored test.

## Periodicity correction validation

Base: d813358e0ac10aa9ef74e19d579a8da4ba7532ea.
The derivation uses the repository's defining sum, binary spacing and the triangle inequality.
No external source, fixture value or library arithmetic is added or changed.
The per-transform f64 tolerance stays `eps = 1e-10`; f32 uses `eps = 1e-5`.
Each call is checked against a direct sum with `eps * sum |c_j|`.
Only the comparison between different represented inputs adds the representation term.
The rounded-input matrix includes shifts of zero, one and 1024 periods in both directions.
It tests both signs, both precisions, zero and half-period coordinates, and one, eight and nine modes.
The bit check first proves equal remainder bits for distinct f64 coordinates.
It checks both signs and all three mode counts.

- `cargo test --offline --locked --test sverif periodicity`: 2 passed, 0 failed, 0 ignored in 0.05 seconds.
- `cargo test --offline --locked --test sverif`: 43 passed, 0 failed, 0 ignored in 3.17 seconds.
- `cargo clippy --offline --locked --test sverif -- -D warnings`: exit 0.
- `XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`: exit 0; last line `GATE GREEN`. The unpacked crate passes 124 tests. The existing F5 skip and missing-test gaps remain open.

SVERIF: B 2026-12-27 bc26d87b15b964633ef2646bb517892454a4f496

## Round 2 retained contracts

`public_doc_contract` checks all 31 public functions in the six named modules.
Each has a running example, an error section and explicit precision and convention text.
The eight new examples cover six plan methods and both batch uncertainty calls.
Angles use radians. Type 3 phases use point-target dot products.
Type 3 output follows target order. Other transforms state integer mode order and exponent sign.
Scratch queries and polar state where mode order or sign does not apply.
Geometry and kernel coefficients use f64 before conversion. Transform arithmetic uses the caller's type.
Direct sums and polar use the caller's type. No published coefficient table is used.
The bibliography register retains unread-source limits; this row adds no source or formula.
Validation failures preserve output. Arithmetic overflow and later batch failures have separate rules.

`binding_doc_contract` checks the four named pages and the sample below.
The pages list supported calls and map invalid input, length and overflow errors.
C adds null-pointer and internal status values. JavaScript exposes `kind`, `argument` and `reason`.
Go retains legacy write-error types without a transform that returns them.
The cgo null and internal cases return formatted errors, rather than a typed transform error.

### Reproducible sentence sample

The sample selects prose from the README and the four audited binding pages.
Each row quotes one sentence verbatim after whitespace normalization.
The length rule is at most 25 whitespace-separated words per sampled sentence.
The contract verifies the source text, count of 20 sentences and each length.
This sample checks sentence length, not every ASD-STE100 vocabulary rule.

<!-- sentence-sample:start -->
| id | page | sentence |
|---|---|---|
| S01 | README.md | This program adds up two points with equal strength at three modes. |
| S02 | docs/go.md | It uses the Go standard library only. |
| S03 | docs/go.md | It has no state and does not allocate in the transforms: you give the scratch memory. |
| S04 | docs/go.md | An exported Go name does not start with the package name. |
| S05 | docs/go.md | The doc comment of each Go function names the Rust function. |
| S06 | docs/go.md | Angles are in radians. |
| S07 | docs/c-api.md | It has no state, no allocation and no thread-local data. |
| S08 | docs/c-api.md | No panic goes through the C boundary. |
| S09 | docs/c-api.md | The header is `capi/include/ricemath_nufft.h`. |
| S10 | docs/c-api.md | You do not need a Rust toolchain. |
| S11 | docs/c-api.md | The licences are in the top folder. |
| S12 | wasm/js/README.md | Non-uniform Fourier transforms for web pages and Node. |
| S13 | wasm/js/README.md | The package uses the Rust library through WebAssembly. |
| S14 | wasm/js/README.md | It has no wasm-bindgen or runtime dependency. |
| S15 | wasm/js/README.md | The Rust wasm target must be installed first. |
| S16 | wasm/js/README.md | Each instance has its own memory. |
| S17 | go/README.md | It is written in Go and uses the standard library only. |
| S18 | go/README.md | There is no release yet. |
| S19 | go/README.md | Use the folder `go/` of the repository. |
| S20 | go/README.md | Use `errors.As` to read the fields. |
<!-- sentence-sample:end -->

### Oracle regeneration and batch trace

Run `python3 -I tools/sverif/fresh_points.py --audit-fixtures`.
It runs the unchanged oracle generator in temporary storage under `target/`.
It compares the column header and all 128 numeric rows, then verifies committed manifest hashes.
The generated manifest uses the temporary output path; that path is expected to differ.
The generator header can differ only in its Python or mpmath version metadata.
The command prints both headers if that happens. Numeric differences fail the command.
Neither `tests/fixtures/` nor `tools/oracle/` is changed.

There are zero batch-named fixture rows. Literal D7.4 remains a coverage gap.
`batch_oracle_reuse` traces both batches directly to `type1_1d` and `type2_1d` oracle rows.
It repeats each vector twice, checks both signs, and runs with f64 and f32.
`tests/plan.rs::fixtures_f64_and_f32` separately replays `type1_1d` rows through plans.
Shared batch uncertainty uses the line uncertainty path; no batch-named variance oracle row is claimed.

### Numeric bound audit

The spec `validation` entries name tests, but give no numeric tolerance constants.
The transform `range_note` entries define accepted eps ranges, not an extra error multiplier.
The audit therefore uses eps times the oracle scale for the new transform and batch replays.
No tolerance was widened. The former fresh replay multiplier of 10 was removed.

| checks | bound and reason |
|---|---|
| Fresh transforms and batch oracle reuse | `eps * scale`; scale is the oracle's strength scale. |
| Fresh polar | `64 * T::EPSILON * max(abs(reference), 1e-3)`; a roundoff allowance for the derivative and square-root operations, not a transform eps. |
| `eps_table_f64_and_f32` | `eps * L1(strengths)`, as requested by D2.5. |
| Uncertainty versus direct variance | `eps * scale`; compares the squared-kernel Fourier sum on its variance scale. |
| Value-bit and deterministic checks | Exact bit comparisons; no numeric allowance. |
| Linearity, adjoint, shift and permutation | Multiple approximate transforms accumulate error; bounds include coefficient and input norms. They do not define a single-transform accuracy limit. |
| Monotonic error check | `last * 1.0000001 + 1e-15` allows roundoff when comparing measured errors near machine precision. |
| Periodicity and extreme-position probes | Existing absolute bounds remain; these probe coordinate reduction, rather than establish a sharper global eps claim. |
| Polar identities and zero-mode probes | Existing roundoff bounds remain for fixed exact identities. |
| Monte Carlo tests in module suites | Sampling bounds measure statistical agreement; they are not deterministic transform tolerances. |

Existing module fixtures use `10 * eps`; wasm fixtures use `12 * eps`.
Those multipliers are not specified by the YAML validation entries.
A green gate does not prove the global literal D7.5 assertion for every existing suite.
This row records that limit and adds stricter retained oracle checks.

### Error and execution audit

Both finite-extreme tests now require `Error::Overflow { function: "nufft1" }`.
The direct-sum extreme test requires `Overflow` naming `nudft1_direct`.
`Overflow` has a function field rather than an argument field.
Polar edge cases require `InvalidInput` naming `value` or `variance`.
No `is_err()` error assertion remains in `tests/sverif.rs`.

The gate explicitly runs both million-point line measurements and `nufft1_time` in release mode.
Each command has a 60-second timeout; timing values remain measurements, not speed requirements.
The Python source check builds a wheel offline and loads only its extracted library.
The installed-wheel check verifies the installed distribution and executes its transform.
Missing tools, libraries and wheel-build failures now fail rather than skip.
F6 remains a separately named ignored periodicity regression. It is outside this row.
D7.6 is therefore not claimed globally closed.
The existing MATLAB runner also still reports zero tests for `test_replay` and `test_shapes`.
That separate runner gap is outside this row.

The Rust crate archive excludes binding pages and Python tools.
In that archive, the documentation contract checks the packaged Rust comments and README.
The fixture contract checks all 128 packaged rows and replays the batch oracle comparisons.
Each test prints this source-only audit limit when run with `--nocapture`.
The workspace run checks the full binding pages and performs actual oracle regeneration.
No package test needs Python, Node or Git.

### Focused execution results

- `cargo test --offline --test sverif`: 46 passed; the separate F6 regression remains ignored.
- `cargo test --offline --doc`: 32 passed, with no ignored doc example.
- `python3 -I tools/sverif/fresh_points.py --audit-fixtures`: 128 numeric rows match; generator metadata matches; zero batch-named rows.
- Release line measurements: two tests passed in 6.99 seconds, with zero ignored tests.
- Release `nufft1_time`: one test passed in 0.61 seconds, with zero ignored tests.
- Focused wheel contract: four tests passed in 3.216 seconds, with no skip.

### Full gate result

`XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` exited 0.
Its last line was `GATE GREEN`.
The crate archive passed 135 tests without Python, Node or Git.
The gate ran both line timing tests in 8.75 seconds and the benchmark test in 0.50 seconds.
Each timing command reported a positive test count and zero ignored tests.
Python discovery passed 23 tests in 6.428 seconds with no skip.
Installed-wheel discovery passed 23 tests in 4.736 seconds with no skip.
The final polar bound retains the original `1e-3` scale floor and uses machine precision.
This keeps the bound tighter than the previous bound for small reference values too.
The SVERIF suite and its clippy check were rerun after that final tightening.
Protected fixtures, oracle code and common test helpers match the assigned base.

### Static type recheck

The wheel check uses explicit failure branches for a missing manifest or library.
The fixture audit sets the module output path through its namespace.
Pyright reports zero errors and zero warnings for both changed Python files.
Lint standard v1 passes with its existing baseline.
The full gate exits 0 and ends with `GATE GREEN`.
The line timing tests pass in 7.93 seconds; the benchmark passes in 0.53 seconds.
Python discovery passes 23 tests in 6.757 seconds with no skip.
Installed-wheel discovery passes 23 tests in 3.411 seconds with no skip.

## Round 2 fix: MATLAB runner

- `matlab/tests/run_tests.m` now adds one failure for each missing required test file (test_pkg, test_replay, test_shapes), for each file with zero tests, and for an empty discovery. It puts the test folder on the path before each test.
- `matlab/tests/test_pkg.m` restores the path when it ends.
- `matlab/tests/test_runner.m` proves that the runner rejects a missing test and an empty discovery.
- The full gate was not run in this session: no MEX file was built.
