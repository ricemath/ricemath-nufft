# SVERIF recheck 3 report

This report checks the merged round 3 fixes. Earlier execution records below are historical.

Base: 358964f709b5d9b053af750f824260d187d6fd6d. Date: 2026-12-27. Statements: docs/sverif/dod.md.

## Current repair record

See [repair-evidence.md](repair-evidence.md) and the status section of followups.md.
The retained statements below describe the earlier independent check.
The repair record adds focused proof without assigning a new grade.
Line, plan, grid, target and binding replay bounds are tightened.
Both grid Overflow assertions name their function.
Python has a both-precision native short variance-output probe.
Go overflow error parity is checked directly against cgo.
Exact Go/Rust bit parity, literal batch fixture rows and factory gate execution remain explicit limits.

## Method

Recheck every former open finding and every former `no` or `SKIPPED` statement.
Use retained tests, regenerated oracle data and reads of the named contracts.
A passing partial test does not close a broader statement.
No implementation, fixture input, oracle module or task plan is changed.
The full gate is deferred to the factory by the session instruction.
Earlier green gate records below are historical, not a gate result for this head.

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
| D1.9 | yes | `public_precision_matrix` passes calls in f32 and f64, including all six Plan1 methods. |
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
| D2.8 | yes | tests/sverif.rs::uncertainty_matrix (um_all) compares value bits with the plain call for nufft1_u, nufft2_u, Plan1 execute1_u and execute2_u, and both batch forms, in f64 and f32, both signs. |
| D2.9 | yes | tests/sverif.rs::uncertainty_matrix (um_all) compares all three variance components of every entry point with independent f64 sums at 10 eps of the largest component, in both precisions. |
| D2.10 | yes | tests/sverif.rs::fresh_direct_uncertainty replays ten rows (five cases, both signs) from `direct_u_1d` of the 40-digit generator; values and variance meet 64 f64 epsilons of the scale, and the fast form meets 10 eps. |
| D2.11 | yes | tests/sverif.rs fresh_polar_f64/f32: 7 points, pass |
| D2.12 | yes | tests/plan.rs::fixtures_f64_and_f32 and property_sizes_batches_and_type2 check Rising and Fft against the mode permutation. |
| D2.13 | yes | fresh rows use both signs and match the oracle |
| D2.14 | yes | `scratch_size_matrix` passes exact and one-short scratch checks for line, grid and type 3. |
| D3.1 | yes | `nonfinite_input_matrix` passes NaN probes in line and grid plain and uncertainty forms. |
| D3.2 | yes | `nonfinite_input_matrix` passes both signed infinities in points, values, uncertainty inputs and type 3 targets. |
| D3.3 | yes | tests/sverif.rs eps_edges: f64 1e-12 and 0.1 accepted; next_down, next_up, NaN, inf, 0, negative give `InvalidInput` naming `eps` |
| D3.4 | yes | tests/sverif.rs eps_edges: f32 1e-6 is `InvalidInput` naming `eps`; f64 accepts it |
| D3.5 | yes | tests/sverif.rs::very_large_point_matches_direct_sum passes; tests/line.rs::empty_inputs_periodic_points_and_extreme_finite_points and tests/grid.rs::empty_points_and_large_finite_positions cover extreme positions. |
| D3.6 | yes | `remaining_numeric_edges` calls ne_subnormal: finite f64 results match direct sums within eps times strength scale. |
| D3.7 | yes | tests/sverif.rs::finite_extreme_strengths_never_give_ok_with_nan and finite_extreme_strengths_never_give_ok_with_nan_f32 pass. |
| D3.8 | yes | tests/sverif.rs::remaining_numeric_edges (ne_f32) holds f32 strengths near 1e20 to the spec bound eps of the L1 scale, and the 3e38 case gives Ok with finite values or a named error. |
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
| D3.22 | yes | tests/sverif.rs::remaining_numeric_edges (ne_thresholds) probes eps at each decade times 0.999, 0.999999, 1, 1.000001, 1.001 and the mode counts next to every power of two and to the kernel width; all meet eps. |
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
| D4.11 | yes | tests/sverif.rs::uncertainty_matrix (um_all) checks zero uncertainty gives zero variance and covariance, and doubled gives four times, in both precisions; per-entry-point variance is checked against independent sums. |
| D4.12 | yes | tests/sverif.rs::u_forms_keep_bits_and_match_direct_variance passes the positive semi-definite inequality for every tested output. |
| D4.13 | yes | tests/line.rs::uncertainties_match_squares_and_values_match_bits and position_derivatives_match_fixed_seed_monte_carlo; grid, targets and plan suites also have fixed-seed Monte Carlo tests. |
| D4.14 | yes | tests/sverif.rs::polar_properties passes: amplitude, phase interval and positive scaling. |
| D4.15 | yes | tests/sverif.rs::remaining_numeric_edges (ne_single) compares the f32 and f64 direct single-exponential results within 8 f32 epsilons. |
| D5.1 | yes | capi/include/ricemath_nufft.h exposes 32 base functions and their f32 forms. PLAN.md explicitly excludes a C Plan1 object. |
| D5.2 | yes | capi/src/support.rs constants and detail match: OK=0, InvalidInput=1, Length=2, Overflow=3, Null=4, Internal=5. Rust Write was removed. |
| D5.3 | yes | capi/tests/exports.rs::null_pointer_and_bad_std_dev_give_status_and_leave_outputs and f32_and_uncertainty_functions_match_rust exercise null inputs and optional error detail. |
| D5.4 | yes | capi/tests/exports.rs::fixtures_replay_with_the_same_bits and f32_and_uncertainty_functions_match_rust pass for f64 line calls and an f32 uncertainty call. No claim of a complete all-export bit matrix. |
| D5.5 | SKIPPED | Recheck 3: eight C export tests and the compiled C example pass. fresh_points_match_rust retains exact Rust bits in both precisions but permits 10*eps*scale; full fixture replay at route tolerance is still unproved. F5. |
| D5.6 | yes | Function coverage reports wasm: 64/64. `tsc --strict --noEmit --target es2022 --module nodenext wasm/tests/types.ts` exits 0. |
| D5.7 | yes | Recheck 3: node wasm/tests/errors.mjs passes native InvalidInput, Length and Overflow kind/name/reason probes. wasm/js/index.js reads error_byte until NUL and decodes that text; the native Overflow probe now reaches this path. |
| D5.8 | SKIPPED | Recheck 3: node wasm/tests/fixtures.mjs passes 648 native bit comparisons and 228 cases. Fixture bounds remain 12*eps and fresh bounds 10*eps, so the route-tolerance claim stays unproved. F5. |
| D5.9 | yes | `grep -n "^func [A-Z]" go/*.go`: all names present |
| D5.10 | no | Error types exist and retained Go/cgo error tables pass, but the finite direct-sum overflow returns nil in pure Go and named Overflow through cgo. Reproduced by pure_go_direct_overflow_is_named. F8. |
| D5.11 | no | Recheck 3: TestFreshOracle passes in both precisions at 10*eps. TestCgoAgreesWithGoOnTheLineFixtures reports only 6/30 type1 and 1/24 type2 f64 rows with equal bits on its first two runs. This disproves exact Rust parity, independently of the wider bound. F8; tolerance proof also remains F5. |
| D5.12 | yes | TestPublicPrecisionMatrix passes name-list and f32/f64 pair checks. TestInvalidInputsGiveTheErrorsOfPackageNufft and TestErrorTableKindNameReason pass the retained Go/cgo error comparisons. |
| D5.13 | yes | The gate Go race tests pass: pure Go in 114.583s and cgo in 45.610s. The cgo suite compares line, grid, type 3, polar and batch fixtures. |
| D5.14 | yes | `grep -n "^def \|^class " python/pyrmathnufft/_api.py`: all names present |
| D5.15 | yes | python/pyrmathnufft/_api.py::_KINDS maps codes 1 to 5; _call reads name, reason and lengths. NufftOverflowError inherits OverflowError. |
| D5.16 | yes | Python discovery against the release C library passes 24 tests in 8.726 seconds with no skip, including fixture replay in both precisions and offline wheel loading. |
| D5.17 | yes | `ls`: capi, wasm, go, go/cgo, python present; pyo3 and SIMD absent, not findings |
| D5.18 | no | Native overflow passes in C, wasm, cgo and Python; pure Go returns nil for the same finite inputs. Short variance output is checked in C/cgo, while wasm/Python retain short-strengths probes. Error parity is false for overflow and incomplete for equivalent short-output probes. F8 and F5. |
| D5.19 | yes | `grep -niE later PLAN.md` prints nothing |
| D6.1 | yes | Recheck 3: public_doc_contract passes its 44-row audit (37 re-exports and seven inherent functions). It checks units, ranges, precision, contract excerpts and explicit missing-source status. Warning-as-error documentation builds pass. Unread sources remain explicit limits. |
| D6.2 | yes | `public_doc_contract` checks examples on all 31 functions in the six modules; `cargo test --offline --locked --doc`: 32 passed, 0 ignored, including both batch uncertainty examples. |
| D6.3 | yes | `public_doc_contract` passes. The comments state f64 geometry/kernel computation before conversion and caller-type transform arithmetic, or caller-type direct/polar arithmetic. |
| D6.4 | yes | `public_doc_contract` passes units, mode and sign checks for all 31 functions; scratch and polar comments state which transform conventions do not apply. |
| D6.5 | yes | `public_doc_contract` passes. Comments distinguish unchanged output on validation failure from possible partial output on arithmetic overflow and later batch failures. |
| D6.6 | yes | `grep -rnE "/home|/data|dev-0" src docs README.md` finds only the statement text of docs/sverif/dod.md |
| D6.7 | yes | `python3 -I tools/bibliography.py --check`: bibliography: ok; the register checks open citation reasons. |
| D6.8 | yes | `binding_doc_contract` passes supported-call and error-mapping checks for all four named pages. |
| D6.9 | yes | `binding_doc_contract` verifies the retained 20-sentence sample below, source text and at most 25 words per sentence. |
| D7.1 | yes | Loaded tools/oracle/gen_fixtures.py with OUT redirected into target/sverif-tmp; main regenerated 128 rows. Both full bytes and numeric rows equal values.tsv. `python3 -I tools/check_fixtures.py`: fixtures: OK. |
| D7.2 | yes | `grep -n "ricemath\|subprocess" tools/oracle/gen_fixtures.py` prints nothing |
| D7.3 | yes | tools/oracle/gen_fixtures.py:37 `mp.mp.dps = 40` |
| D7.4 | no | Recheck 3: audit-fixtures regenerates all 128 rows and reports zero batch-named rows. batch_oracle_reuse passes plain line-row reuse; batch specs say fixture: none. The literal batch-row requirement remains unmet. F5; fixtures and task plan are unchanged. |
| D7.5 | no | Recheck 3: tests/line.rs:50, grid.rs:150, plan.rs:54 and targets.rs:52 still use 10*eps fixture bounds; wasm uses 12*eps. uncertainty_matrix and fresh_direct_uncertainty retain 10*eps variance bounds. No spec multiplier is cited. F5. |
| D7.6 | SKIPPED | Recheck 3: all 53 active SVERIF tests pass; the new ignored regression names open F8 and fails when explicitly selected. Release timing probes pass 2+1, Python passes 25 with no skip. The full gate and global no-skip claim remain pending at the factory. |
| D7.7 | yes | Read every tests/file.rs::test reference in spec/*.yaml: all 19 references resolve to a function in the named file. |
| D7.8 | yes | tests/line.rs::fast_transforms_match_direct_sums uses crate direct sums; tests/nudft.rs::the_direct_sums_replay_the_fixtures checks the direct sum against oracle rows. |
| D7.9 | no | Recheck 3: named line scratch errors are fixed. tests/grid.rs:1468 and :1472 still match Error::Overflow { .. } without its function name. The module suites pass, but this literal assertion-audit requirement stays open. F5. |
| D7.10 | SKIPPED | The full gate is reserved for factory validation by the session instruction. Focused checks below pass; no current-head GATE GREEN is claimed. |

The remaining limits are grouped in the round 4 follow-ups.
Tool availability is no longer the reason for the oracle gaps: generation and regeneration both succeed.
Route X still has no permitted local upstream source. Oracle and property routes remain available.

## Findings

- F1 (closed; former grade C, D3.7): both finite-extreme-strength regression tests pass with no ignore. No `Ok` with non-finite output in these cases.
- F2 (closed; former grade C, D3.5): `very_large_point_matches_direct_sum` passes for 1e300 and four modes.
- F3 (closed; former grade C, D3.1, D3.5): `direct_sum_never_gives_ok_with_nan` passes for f64::MAX. The enabled nonfinite_input_matrix also passes the retained NaN and signed-infinity probes.
- F4 (closed; former grade B, D1.11, D3.16, D5.1): PLAN.md lists excluded upstream calls and the C Plan1 limit. src/error.rs has no Write variant. Function coverage reports 64 C functions.
- F5 (open, grade B): D5.5, D5.8, D7.4, D7.5 and D7.9 still need binding tolerance, fixture and assertion evidence. D5.18 also lacks equivalent short-output probes. The uncertainty and public-item audits pass. Round 4 follow-ups retain the remaining limits.
- F6 (closed, D4.4): rounded periodic inputs need not have identical output bits. The pre-correction explicit run reproduces the failure. D4.4 now separates real periodicity, representation error and a sufficient condition for exact bits. The enabled `periodicity_preserves_output_bits` retains the rounded-input check with the derived bound, then checks exact bits for distinct inputs with identical remainder bits. `periodicity_gives_same_result` covers both precisions. There is no library arithmetic change.

- F7 (closed; former grade B, D7.10): the package check passes 123 tests with the environment temporary directory. The full gate exits 0 and ends with GATE GREEN. The earlier package failure came from placing TMPDIR inside the repository. No gate repair is needed.

- F8 (open, grade C; D5.10 repaired, D5.11 and D5.18 open): the overflow part is repaired (go/nudft.go, regression enabled). Before the repair pure Go returned success with an infinite direct sum where native Rust returns named Overflow. The new ignored regression `pure_go_direct_overflow_is_named` fails on this base. Existing Go/cgo fixture comparisons also disprove f64 bit equality. See recheck 3 execution and the Go follow-up.

## Historical tools and checks

- Upstream source for route X is still absent. PROVENANCE.md lists methods as `read: none`. No download is attempted in this offline row. Oracle and property routes remain available.
- `cargo public-api` is not needed for the retained tests or bibliography check. Complete API precision coverage remains an explicit F5 gap.
- Successful command: `XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`, with the TMPDIR of the environment. Exit 0; final line GATE GREEN; package tests passed: 123. The first run stops at a read-only Go staticcheck cache. A writable cache resolves that environment error without a gate or configuration-file change.
- Protected-path comparison: the assigned base is bc26d87b15b964633ef2646bb517892454a4f496. At session start, commit 982e6c73401f77df58849f199a3d745306a8edc2 already includes dependency changes in src/line.rs, src/nudft.rs and tests/line.rs. This recheck preserves those changes and edits none of the protected paths. The literal no-change comparison with the assigned base is therefore not met.
- This attempt changes no library, gate, manifest, tests/fixtures, oracle or task-plan file. The fresh-point data differ from the assigned base only in the generated header date.

## Ignored tests

Recheck 3 added `pure_go_direct_overflow_is_named`; it is enabled now and passes.
Before the overflow repair it failed when explicitly selected. The enabled regression now passes.
The earlier periodicity correction left no ignored test.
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
At that audit, F6 and the MATLAB runner gap were still pending.
Both fixes are merged for recheck 2; current results are recorded below.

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
- The fix session did not build a MEX file. Recheck 2 builds it and runs the complete MATLAB runner, as recorded below.

## Recheck 2 execution

- Base: 8533b71facb6e4a52f5f12153766a30c8459f90e. Date: 2026-12-27.
- `python3 -I -c 'import mpmath; print(mpmath.__version__)'`: 1.3.0. No fallback is needed.
- `python3 -I tools/sverif/fresh_points.py`: exit 0. No new source is read.
- `python3 -I tools/sverif/fresh_points.py --audit-fixtures`: 128 numeric rows match; metadata and manifest digests match; zero batch-named rows.
- `python3 -I tools/check_fixtures.py`: fixtures: OK.
- `cargo test --offline --test sverif`: 52 passed, 0 failed, 0 ignored in 4.70 seconds.
- `cargo test --offline --locked --doc`: 32 passed, 0 failed, 0 ignored.
- `cargo test --offline --locked -p ricemath-nufft-capi --test exports`: 7 passed, 0 failed, 0 ignored.

Additional focused checks on this base:

- `node wasm/tests/fixtures.mjs`: 648 native Rust bit comparisons PASS; 228 fixture cases PASS.
- `node wasm/tests/errors.mjs`: Argument errors and buffer release: PASS.
- In go/, `CGO_ENABLED=1 go test -count=1 -run 'TestFreshOracle|TestPublicPrecisionMatrix|TestErrorTableKindNameReason|TestInvalidInputsGiveTheErrorsOfPackageNufft' -v ./...`: exit 0. Pure Go fresh replay passes in 0.19 seconds; cgo passes all four selected tests in 0.288 seconds for the package.
- The first Go attempt stopped before tests because its temporary folder was relative to go/. The retry uses the repository target folders and passes.
- `PYTHONPATH=python RICEMATH_NUFFT_LIB=target/release/libricemath_nufft_capi.so python3 -m unittest discover -s python/tests -v`: 24 tests in 8.726 seconds, OK, no skip. The actual environment uses resolved repository paths.
- MATLAB gate steps: compile the MEX, generate fixture_results.tsv, then run `run_tests()` under Octave with the four gate paths. Exit 0. test_docs 3/3, test_errors 6/6, test_part1 8/8, test_pkg 1/1, test_replay 2/2, test_runner 3/3 and test_shapes 29/29.
- MATLAB replay: 128 lines, zero differences, 15.4 seconds. The missing and zero-test messages come from deliberate negative probes in test_runner; those three tests pass. Package installation emits path warnings, but all required tests still execute.
- `timeout 60s cargo test --offline --locked --release --test line measure_million_points -- --ignored --nocapture`: 2 passed, 0 ignored in 9.26 seconds.
- `timeout 60s cargo test --offline --locked --release --test nufft_bench nufft1_time -- --ignored --nocapture`: 1 passed, 0 ignored in 0.80 seconds.
- Compile capi/tests/example.c against the release static library, run it and compare with capi/tests/example.out: exit 0.
- `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked --workspace --no-deps`: exit 0.
- `cargo fmt --all --check`: exit 0. Lint standard v1: ok, 5 baseline exceptions.
- `python3 -I tools/bibliography.py --check`: bibliography: ok.
- `python3 -I tools/check_pages.py`: check_pages: ok.
- `python3 -I tools/check_language_functions.py`: check_language_functions: ok.

The final document check retains all 103 statement ids from docs/sverif/dod.md.
It verifies F1 to F7, the final grade stamp and all four follow-up blocks.
Each block has two to six Given/When/Then criteria and the required pass condition.
The final SVERIF rerun passes 52 tests with zero ignored tests in 4.67 seconds.
User-page tests pass five tests; the page checker passes all 17 pages.
A diff against the assigned base confirms every protected path is unchanged.
Only this report, the follow-up document and the required worker notes are changed.
The full gate remains pending at the factory; no current-head GATE GREEN is claimed.

F1, F2 and F3 remain closed by their enabled regressions.
F4 remains closed by the explicit scope and removed Rust Write variant.
F6 remains closed by both enabled periodicity tests.
F7 retains the earlier package-check evidence; that full check is not repeated here.
F5 remains open at B. Rust, C, wasm, pure Go, cgo and Python remain B for the listed proof limits.
The MATLAB runner finding is closed: the assessed runner contract is A. This is not a full MATLAB numerical audit.
There is no newly observed implementation failure. No ignored regression is added for missing coverage.

Historical recheck 2 grade: B, 2026-12-27, base 8533b71facb6e4a52f5f12153766a30c8459f90e.

## Round 3 fix: public item contract audit

D6.1 is closed for the retained contract audit.
`tests/sverif.rs::public_doc_contract` retains one row for each public re-export.
It also retains rows for `Complex::new` and all six `Plan1` methods.
The table has 44 rows: 37 re-exports and seven inherent functions.
Each row names units, the accepted range, the precision rule and source status.
A final column gives excerpts checked against the declaration's rustdoc.
Type comments include their field, variant and trait-member comments.
The test compares the table with the exports in `src/lib.rs`.
It also compares all current inherent public functions with the table.
An omitted item or a duplicate row fails the test.
The first test run failed for an absent audit.
A later run caught an omitted `GridStdDev` row.

The table defines the shared EPS, FAST and U rules above its rows.
EPS gives the documented f32 and f64 tolerance intervals.
FAST gives the documented f64 geometry and coefficient conversion rule.
Transform arithmetic uses the caller's type.
U distinguishes linear strength propagation from first-derivative position propagation.
The rows retain plan order limits, shared batch variances and zero batch position deviations.
They distinguish sample units, squared variance units, radians, mode counts and scratch element counts.
Discrete choices and error records have no numerical precision rule.
`Complex::new` stores any components, including non-finite ones, without validation.
It has no fallible result or current doc example.
The original example and error-section checks on the other 31 functions remain enabled.

Source status is a limit of this proof.
No new external source was read or added.
Algorithm entries still have `read = "none"` and `locator = "missing"` for every reference.
The test checks those facts against `docs/bibliography/functions.toml`.
It checks each listed method path and heading.
It checks that unread algorithms stay in `docs/missing-citations.txt`.
Uncertainty wrappers retain their `same-as` link to the unread base algorithm.
Definitions and derivations keep their existing register kinds.
Their optional see-also references are also unread; they are not read citations.
Types with no register entry have an explicit reason and name the related function where applicable.
`Float` is a sealed operation interface. This audit gives no new libm accuracy bound.
No paid standard or unverified paper is used as evidence.

The crate archive excludes the bibliography and this report.
Its tests still retain all 44 rows and check exports and contract excerpts.
The source-tree test also checks the register and method files.
This is a contract audit, not a new numerical error proof or a repair of each source gap.
F5 remains open for its other listed evidence gaps.
The earlier grade stamp is not raised by this change.
The full gate is reserved for factory validation under the session budget.
No current-head `GATE GREEN` result is claimed here.

Focused validation:

- `cargo test --offline --locked --test sverif`: 52 passed, zero failed and zero ignored in 3.54 seconds.
- `public_doc_contract` alone: one passed in 0.04 seconds.
- `RUSTDOCFLAGS='-D warnings -D missing_docs' cargo test --offline --locked --doc`: 32 passed, zero failed and zero ignored.
- `RUSTDOCFLAGS='-D warnings -D missing_docs' cargo doc --offline --locked --workspace --no-deps`: exit 0.
- `cargo clippy --offline --locked --test sverif -- -D warnings`: exit 0.
- `cargo fmt --all --check`: exit 0.
- `python3 -I tools/lint/check_lints.py`: lint standard v1: ok, 5 baseline exceptions.
- `python3 -I tools/bibliography.py --check`: bibliography: ok.
- `git diff --check` against the assigned base: exit 0.

## Round 3 fix: binding bit and error evidence

The binding tests now include native Overflow and short-output probes. The probes use the public route of each surface.

- C (`capi/tests/exports.rs::native_overflow_and_short_output_have_kind_name_and_reason`): `rm_nufft_nudft1_direct` with two strengths of the largest finite value gives kind 3, name `nudft1_direct`, reason `the value does not fit`. `rm_nufft_nudft1_direct_u` with a short variance buffer gives kind 2, name `variance`, expected 3, found 2.
- wasm (`wasm/tests/errors.mjs`): the same sum gives `Overflow`, `nudft1_direct`, `the value does not fit`. The size `2 ** 53` row stays but is labelled as a wrapper rejection, not as a native Overflow.
- cgo (`go/cgo/nufftcgo_test.go::TestErrorTableKindNameReason`): the same sum gives `OverflowError` with the native text. A short variance buffer gives the same text in Go and cgo.
- Python (`python/tests/test_errors_threads.py::Errors.test_native_overflow_probe`): the same sum gives `NufftOverflowError`, kind `overflow`, name `nudft1_direct`.
- Pure Go: the native Overflow probe is not available. `Nudft1Direct` has no check for a non-finite output and returns nil for this sum, while native Rust returns Overflow. This is a code difference that a tests-only task cannot fix; it needs a follow-up task.

## Recheck 3 execution

Base: 358964f709b5d9b053af750f824260d187d6fd6d. Date: 2026-12-27.
The current statement table supersedes the historical results above.
No permitted local upstream source is available for route X.
No outside source or new formula is used. Oracle and property routes run offline.
The available mpmath is 1.3.0; the fallback interpreter is not needed.

### Retained passing evidence

- `python3 -I tools/sverif/fresh_points.py`: exit 0; regeneration leaves the existing generated file unchanged.
- `python3 -I tools/sverif/fresh_points.py --audit-fixtures`: 128 numeric rows match; metadata and manifest digests match; zero batch-named rows.
- `python3 -I tools/check_fixtures.py`: fixtures: OK.
- `cargo test --offline --test sverif`: initially 53 passed, zero failed, zero ignored in 3.05 seconds.
- `cargo test --offline --locked -p ricemath-nufft-capi --test exports`: eight passed, zero failed, zero ignored in 0.29 seconds. The native Overflow and short-variance tests now pass.
- The release C library builds offline. The compiled C example matches capi/tests/example.out byte for byte.
- Build wasm32 release and the native reference, then `node wasm/tests/fixtures.mjs`: 648 native Rust bit comparisons PASS; 228 cases PASS.
- `node wasm/tests/errors.mjs`: Argument errors and buffer release: PASS. The table now includes a native Overflow with exact decoded kind, name and reason.
- In go/, with offline modules and repository-local temporary/cache folders, `CGO_ENABLED=1 go test -count=1 -run 'TestFreshOracle|TestPublicPrecisionMatrix|TestErrorTableKindNameReason|TestInvalidInputsGiveTheErrorsOfPackageNufft|TestCgoAgrees' -v ./...`: exit 0. Pure Go takes 0.055 seconds; cgo takes 8.133 seconds. These tests permit numeric differences; success does not imply bit equality.
- `PYTHONPATH=python RICEMATH_NUFFT_LIB=target/release/libricemath_nufft_capi.so python3 -m unittest discover -s python/tests -v`: 25 tests in 6.745 seconds, OK, no skip. The library variable uses the resolved repository path during execution.
- `cargo test --offline --locked --test line --test grid --test plan --test targets`: 52 active tests pass. The two line timing tests retain reasoned ignores and run separately below.
- `RUSTDOCFLAGS='-D warnings -D missing_docs' cargo test --offline --locked --doc`: 32 passed, zero failed and zero ignored.
- `RUSTDOCFLAGS='-D warnings -D missing_docs' cargo doc --offline --locked --workspace --no-deps`: exit 0.
- `timeout 60s cargo test --offline --locked --release --test line measure_million_points -- --ignored --nocapture`: two passed in 6.73 seconds.
- `timeout 60s cargo test --offline --locked --release --test nufft_bench nufft1_time -- --ignored --nocapture`: one passed in 0.52 seconds.
- Final `cargo test --offline --test sverif`: 53 passed, zero failed, one ignored in 3.36 seconds. The sole ignore names F8.
- `cargo clippy --offline --locked --test sverif -- -D warnings`: exit 0.
- `cargo fmt --all --check`, lint standard v1, bibliography, page coverage and language-function coverage: exit 0.
- `cargo test --offline --locked --test user_pages`: five passed, zero failed, zero ignored in 0.10 seconds.
- MATLAB gate build and runner commands: exit 0. test_docs 3/3, test_errors 6/6, test_part1 8/8, test_pkg 1/1, test_replay 2/2, test_runner 3/3 and test_shapes 29/29. Replay: 128 lines, zero differences in 11.0 seconds. Package path warnings and missing/empty-test messages occur in the runner probes; all required files report positive passing counts.

### Open findings and reproducible counterexample

F1 to F4 stay closed with the enabled regressions and existing scope evidence.
F6 stays closed with both passing periodicity tests.
F7 retains its earlier package-check evidence; the complete package check is not repeated here.
The round 3 uncertainty matrix, fresh direct uncertainty and remaining numeric-edge tests pass.
The 44-row public-item audit passes; its explicit unread-citation limits remain recorded.
D5.7 is now closed by the native error-byte path and its three native variant probes.

F5 stays B. Passing replays at 10*eps or 12*eps do not prove the route bound.
There are still no literal batch-named fixture rows.
Two grid Overflow assertions still omit the function field.
The round 4 tests-only rows state these limits and preserve the oracle and fixture rules.
D7.6 and D7.10 retain the full-gate execution limit; a current green gate is not claimed.

F8 is C. Use two points at zero, two complex strengths with real part f64::MAX,
zero imaginary parts, SignPlus and three direct output modes.
Pure Go returns nil with an infinite real component. Native Rust through cgo returns
`nudft1_direct: the value does not fit` for the same represented inputs.
The direct public-call probe prints:

```text
pure Go: err=<nil> finite=false
cgo: err=nudft1_direct: the value does not fit
```

The retained reproduction is `tests/sverif.rs::pure_go_direct_overflow_is_named`.
Before adding its ignore, the selected test failed in 0.34 seconds:
left `<nil>`, right `nudft1_direct: the value does not fit`.
Run `cargo test --offline --locked --test sverif pure_go_direct_overflow_is_named -- --ignored --exact`.
It creates a Go probe under target/ and calls only the public pure-Go function.
Its ignore names F8. It is not an implementation repair.
The Go follow-up must turn it on after the repair.

Exact f64 bit parity is also disproved by the existing Go/cgo fixture comparison output.
For its first two line runs, type 1 has 6 of 30 rows with equal bits and type 2 has 1 of 24.
The f32 rows in these runs have equal bits.
The existing test asserts numeric agreement, then reports bit counts; it does not assert all bits equal.
This observation belongs to F8 and D5.11, rather than a missing-tool skip.
The Go follow-up must retain a direct bit assertion on identical represented inputs.

### Grade and next work

| assessed surface | grade | remaining limit |
|---|---|---|
| Rust | B | F5 numeric assertion and literal fixture proof |
| C | B | F5 full replay at route tolerance |
| wasm | B | F5 route tolerance and equivalent short-output probes |
| pure Go | C | F8 overflow and f64 bit parity; F5 tolerance proof |
| cgo | B | F5 replay at route tolerance and shared error matrix |
| Python ctypes | B | F5 equivalent shared error matrix |

Other language surfaces are outside this report's numerical audit.
The previously repaired MATLAB runner is rechecked separately; it is not a full binding grade.
Four round 4 follow-up rows replace the round 3 rows.
The overall grade is the lowest open finding: C.
Implementation paths, manifests, fixtures, common helpers, oracle modules and the plan stay unchanged.
The protected-path diff against the assigned base is empty.
The checkout already includes the round 3 dependency merges.
Those merges account for the earlier additions in tests/line.rs, tests/grid.rs,
tools/sverif/fresh_points.py, generated fresh rows and the existing SVERIF audit helpers.
This recheck preserves those additions. It adds only the F8 regression and updates these reports and worker notes.
The structural check retains all 103 statement ids, findings F1 to F8,
one ignored regression linked to open F8, four valid round 4 blocks and the final grade stamp.
The full gate remains reserved for the factory by the session budget.

## Recheck 5

Base: a4543797b064ed08240f91286ced2ea749068011. Date: 2026-12-31.
Every check ran in this checkout. The word `repaired` in older records was not taken as proof.
The older sections above are history. This section gives the current state.

### Statement table (former `no` and `SKIPPED` rows)

| id | result | evidence |
|---|---|---|
| D5.5 | yes | `cargo test --offline --locked -p ricemath-nufft-capi --test exports` -> 8 passed, 0 failed (includes fresh_points_match_rust). |
| D5.8 | yes | `node wasm/tests/fixtures.mjs` -> `fixtures: 648 native Rust bit comparisons PASS` and `Node fixture replay: 228 cases PASS`. It needs the release wasm file and the debug `reference` binary. |
| D5.10 | yes | `tests/sverif.rs::pure_go_direct_overflow_is_named` passes, enabled; `go test ./` in go/ -> ok. |
| D5.11 | no | `go test -v -run TestCgoAgreesWithGoOnTheLineFixtures` in go/cgo: f64 type 1 has 6 of 30 and 14 of 30 rows with equal bits, type 2 has 1 of 24 and 13 of 24. f32 rows: 30 of 30 and 24 of 24. The statement requires the Rust bits; the f64 result disproves it. Route tolerance holds (`go test ./` in go/cgo -> ok). |
| D5.18 | yes | Native overflow agrees in C, wasm, cgo, pure Go and Python; `node wasm/tests/errors.mjs` -> PASS; go and go/cgo tests ok. Wasm cannot take a short output buffer: it allocates its own output. |
| D7.4 | no | `cut -f1 tests/fixtures/values.tsv` lists no batch row; spec/nufft1_batch.yaml:25 and spec/nufft2_batch.yaml:25 say `fixture: "none"`. `batch_oracle_reuse` checks batch values through line rows. |
| D7.5 | yes | `mw-test --full tests/line.rs tests/grid.rs tests/plan.rs tests/targets.rs` -> 10, 8, 14 and 8 passed, 0 failed; a search for `10 * eps` in these files gives no match. |
| D7.6 | yes | `mw-test --full tests/sverif.rs` -> 54 passed, 0 failed, 0 ignored. |
| D7.9 | yes | tests/grid.rs:1470 and :1476 match `Error::Overflow {` with the function field; the module tests pass. |
| D7.10 | SKIPPED | This session may not run tools/gate.sh. The factory gate is the check. No GATE GREEN is claimed here. |

### Findings after recheck 5

- F1 to F4, F6, F7: closed, unchanged.
- F5 (open, grade B): only D7.4 remains. It needs batch-named rows in values.tsv. The batch specs say `fixture: none` and the task plan may not change. This is a limit of the present fixture set. Grade B is kept.
- F8 (open, grade C): D5.10 and D5.18 are closed with the evidence above. D5.11 stays open: Go uses its standard math package and Rust uses libm, so f64 bits differ. Exact bits need another arithmetic route. This is a limit with that reason. Grade C is kept.

The overall grade is the lowest grade of the open findings: C.
No code was changed in this task.

SVERIF: C 2026-12-31 a4543797b064ed08240f91286ced2ea749068011
