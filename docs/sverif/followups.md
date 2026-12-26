KEY_TAIL: SVERIF-FIX-1-EXTREME-INPUTS
TITLE: Nufft SVERIF fix 1: no Ok with NaN for the largest finite strengths and points
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1, F2 and F3 of docs/sverif/report.md. Turn on the ignored tests `finite_extreme_strengths_never_give_ok_with_nan`, `finite_extreme_strengths_never_give_ok_with_nan_f32`, `very_large_point_matches_direct_sum` and `direct_sum_never_gives_ok_with_nan` in tests/sverif.rs (remove the `#[ignore]` lines). Files it may change: src/line.rs, src/nudft.rs, src/grid.rs, src/targets.rs, src/plan.rs, src/float.rs, the matching docs and tests/sverif.rs. Reduce a point modulo 2 pi without the rounded constant (or return `Error::InvalidInput` naming `points` above a stated limit), and return `Error::Overflow` when a sum is not finite. Pass when: `tools/gate.sh` exits 0, its last line is GATE GREEN, and `cargo test --offline --test sverif -- --include-ignored` passes.
CRITERIA:
1. Given strengths of f64::MAX or f32::MAX, when `nufft1` runs, then it returns `Error::Overflow` or a finite output, never `Ok` with NaN (tests/sverif.rs, finite_extreme_strengths_never_give_ok_with_nan).
2. Given a point of 1e300, when `nufft1` runs, then each mode equals the direct sum within 10 * eps (tests/sverif.rs, very_large_point_matches_direct_sum).
3. Given a point of f64::MAX, when `nudft1_direct` runs, then it returns an error or a finite output (tests/sverif.rs, direct_sum_never_gives_ok_with_nan).

KEY_TAIL: SVERIF-FIX-2-TESTS-AND-BINDINGS
TITLE: Nufft SVERIF fix 2: close the test gaps of the report (F4, F5)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4 and F5 of docs/sverif/report.md. Add tests for the SKIPPED statements of F5: the eps table (D2.5), the `_u` bit and variance checks (D2.8, D2.9), batch and plan equalities (D2.6, D2.7), the edge probes of D3.1, D3.18 and D3.20, and the properties of D4. Add a call of each `_f32` function to the C replay program, and name the three scratch length functions in python/tests/. Decide whether `Error::Write` stays, and write in PLAN.md which upstream calls are out of scope. Files it may change: tests/sverif.rs, capi/tests/, python/tests/, PLAN.md, src/error.rs. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each eps of the table of D2.5, when `nufft1` runs, then the error is not above eps (tests/sverif.rs).
2. Given the C replay program, when it runs, then it calls every `_f32` function of the header (capi/tests/example.c).
3. Given python/tests/, when they run, then `nufft_scratch_len`, `nufft_grid_scratch_len` and `nufft3_scratch_len` are called.
4. Given PLAN.md, when it is read, then it names each upstream call that is out of scope, and `Error::Write` is built by a function or removed.
