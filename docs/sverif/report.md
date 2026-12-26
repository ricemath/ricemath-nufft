# SVERIF-2 report

Base: 07c5ea14ddb22798dae0b3c65b364e6f3db5728c. Date: 2026-12-26. Statements: docs/sverif/dod.md.

## Method

- Fresh oracle points: `tools/sverif/fresh_points.py` (mpmath at 40 digits, the oracle code of `tools/oracle/gen_fixtures.py`) wrote `tests/sverif/generated/fresh_points.tsv`. No row equals a fixture row after rounding to f64 and to f32. The upstream column is `-`: PROVENANCE.md names no upstream code and none is on the machine (route X: SKIPPED).
- Tests: `cargo test --offline --test sverif` runs 27 tests and passes; 4 ignored tests fail as listed below. f64 runs at eps 1e-12 (3D and type 3 in 3D at 1e-6, to stay under 5 seconds in a debug build), f32 at eps 1e-5. The limit is 10 * eps * scale, as in tests/line.rs.
- Probes: a scratch test printed the outcome of 16 edge calls (largest strengths, empty inputs, `std_dev` edges, count 0, plan before points, subnormal values, scratch overflow). Its code is not kept. The file tests/scratch_probe.rs holds one doc line only and must be removed by the owner (this run may not run `rm`).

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
| D1.9 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D1.10 | yes | `GridStdDev`, `BatchSetup`, `Memory` are named in spec/nufft1_2d.yaml and spec/nufft1_batch.yaml |
| D1.11 | no | F4: PLAN.md has no list of out-of-scope upstream functions; type 3 batch and spreading-only calls are neither in the crate nor excluded; upstream source absent |
| D1.12 | yes | Cargo.toml `[dependencies]` is `libm = "0.2"`; src/lib.rs:16 `#![no_std]`, :17 `#![forbid(unsafe_code)]` |
| D1.13 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.1 | yes | tests/sverif.rs fresh_t1_1d_f64/f32 against the oracle (not the direct sum): pass |
| D2.2 | yes | tests/sverif.rs fresh_t2_1d_f64/f32: pass |
| D2.3 | yes | tests/sverif.rs fresh_t1_2d, t2_2d, t1_3d, t2_3d, f64 and f32: pass; odd and even axes |
| D2.4 | yes | tests/sverif.rs fresh_t3_1d, t3_2d, t3_3d, f64 and f32: pass; coordinates not reduced |
| D2.5 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.6 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.7 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.8 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.9 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.10 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.11 | yes | tests/sverif.rs fresh_polar_f64/f32: 7 points, pass |
| D2.12 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D2.13 | yes | fresh rows use both signs and match the oracle |
| D2.14 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D3.1 | no | F3: `nudft1_direct` gives `Ok` with NaN for a point of f64::MAX (test `direct_sum_never_gives_ok_with_nan`); NaN and inf in points and strengths of `nufft1` give `InvalidInput` (tests/sverif.rs nan_and_inf_points_are_invalid_input); 11 other functions not probed |
| D3.2 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D3.3 | yes | tests/sverif.rs eps_edges: f64 1e-12 and 0.1 accepted; next_down, next_up, NaN, inf, 0, negative give `InvalidInput` naming `eps` |
| D3.4 | yes | tests/sverif.rs eps_edges: f32 1e-6 is `InvalidInput` naming `eps`; f64 accepts it |
| D3.5 | no | F2: point 1e300: nufft1 gives 0.1236+0.9923i, direct sum -0.3379-0.9412i; test `very_large_point_matches_direct_sum` |
| D3.6 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D3.7 | no | F1: f64::MAX and f32::MAX strengths give `Ok` with NaN; tests `finite_extreme_strengths_never_give_ok_with_nan`, `..._f32` |
| D3.8 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D3.9 | yes | probe: phase of 1e300 x 1e300 gives `InvalidInput` naming `targets` |
| D3.10 | yes | probe: no points gives all zero; empty `out` gives `InvalidInput` naming `out` |
| D3.11 | yes | probe: `nufft_scratch_len(1<<32, 1e-6)` is `Overflow` |
| D3.12 | yes | tests/sverif.rs length_and_overflow_variants: zero axis `InvalidInput`; probe: `[1<<20;3]` is `Overflow`, `[1,1]` works |
| D3.13 | yes | tests/sverif.rs nan_and_inf_points_are_invalid_input |
| D3.14 | yes | tests/sverif.rs length_and_overflow_variants (short scratch gives `Length`) |
| D3.15 | yes | probe: `nufft_grid_scratch_len([1<<20;3])` gives `Overflow` |
| D3.16 | no | F4: `Error::Write` is never built in src/ (dead variant) |
| D3.17 | yes | probe: NaN point, `out` marker unchanged after the error |
| D3.18 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D3.19 | yes | tests/sverif.rs polar_edges: pass |
| D3.20 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D3.21 | yes | probe: `execute1` before `set_points` gives `Length` naming `strengths`, no panic |
| D3.22 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D3.23 | yes | fresh rows with 1, 2, 5, 16, 33, 63, 64, 65 modes: pass |
| D4.1 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.2 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.3 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.4 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.5 | yes | tests/sverif.rs point_at_zero_gives_strength_in_every_mode: pass |
| D4.6 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.7 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.8 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.9 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.10 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.11 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.12 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.13 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.14 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D4.15 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.1 | yes | header: 32 base functions and their `_f32` forms; no Plan1 C form (F4) |
| D5.2 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.3 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.4 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.5 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.6 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.7 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.8 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.9 | yes | `grep -n "^func [A-Z]" go/*.go`: all names present |
| D5.10 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.11 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.12 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.13 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.14 | yes | `grep -n "^def \|^class " python/pyrmathnufft/_api.py`: all names present |
| D5.15 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.16 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.17 | yes | `ls`: capi, wasm, go, go/cgo, python present; pyo3 and SIMD absent, not findings |
| D5.18 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D5.19 | yes | `grep -niE later PLAN.md` prints nothing |
| D6.1 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D6.2 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D6.3 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D6.4 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D6.5 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D6.6 | yes | `grep -rnE "/home|/data|dev-0" src docs README.md` finds only the statement text of docs/sverif/dod.md |
| D6.7 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D6.8 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D6.9 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D7.1 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D7.2 | yes | `grep -n "ricemath\|subprocess" tools/oracle/gen_fixtures.py` prints nothing |
| D7.3 | yes | tools/oracle/gen_fixtures.py:37 `mp.mp.dps = 40` |
| D7.4 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D7.5 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D7.6 | yes | `#[ignore]` in tests/nufft_bench.rs:8 and tests/line.rs:835,877 have reasons; python/tests/test_wheel_contract.py:48 skips only when the C library is not built |
| D7.7 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D7.8 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D7.9 | SKIPPED | not checked in this run (40 minute budget); see F5 |
| D7.10 | SKIPPED | not checked in this run (40 minute budget); see F5 |

## Findings

- F1 (grade C, D3.7): `nufft1` with strengths of `f64::MAX` (two points, eps 1e-6) or `f32::MAX` (eps 1e-4) returns `Ok(())` with NaN in every output. Expected: a finite correct result or `Error::Overflow`. Proof: ignored tests `finite_extreme_strengths_never_give_ok_with_nan` and `finite_extreme_strengths_never_give_ok_with_nan_f32`.
- F2 (grade C, D3.5): a point of 1e300 is reduced modulo 2 pi with the rounded constant. `nufft1([1e300], [1], Plus, 1e-6)` mode -2 gives 0.12362583730791289+0.9923289033117663i. The direct sum (libm) gives -0.3378616443327497-0.9411957869055569i. Oracle for `f64::MAX`, mode -2: exp(-2i x) = 0.99995075800934019+0.0099237874093504465i (mpmath at 400 digits); `nufft1` gives 0.3981415652354577-0.9173239853150015i. Proof: ignored test `very_large_point_matches_direct_sum`.
- F3 (grade C, D3.1, D3.5): `nudft1_direct` with a point of `f64::MAX` returns `Ok(())` with NaN in mode -2 (k times the point overflows to inf). Proof: ignored test `direct_sum_never_gives_ok_with_nan`.
- F4 (grade B, D1.11, D3.16, D5.1): `Error::Write` is never built in src/. The C header has no `Plan1` form. PLAN.md does not say whether type 3 batch calls or spreading-only calls are out of scope.
- F5 (grade B): SKIPPED statements: D1.9, D1.13, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.12, D2.14, D3.2, D3.6, D3.8, D3.18, D3.20, D3.22, D4.1, D4.2, D4.3, D4.4, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.10, D5.11, D5.12, D5.13, D5.15, D5.16, D5.18, D6.1, D6.2, D6.3, D6.4, D6.5, D6.7, D6.8, D6.9, D7.1, D7.4, D7.5, D7.7, D7.8, D7.9, D7.10. Reasons: the run had 40 minutes; the cross-platform, wasm, Go and Python replay runs, the doc reads (D6), the full eps table (D2.5) and several edge probes were not made. Coverage: `cargo llvm-cov` is installed but was not run (SKIPPED; coverage is not correctness evidence). `cargo public-api` is not installed: the `pub use` lines of src/lib.rs were compared with spec/ by hand. Binding replay gaps seen by name search: capi/tests/example.c and smoke.c call no `_f32` function; python/tests/ never names `nufft_scratch_len`, `nufft_grid_scratch_len` or `nufft3_scratch_len`.

## Tools missing

- Upstream source for route X: absent (PROVENANCE.md `read: none`).
- `cargo public-api`: not installed.
- A network download was not tried.

## Ignored tests

`cargo test --offline --test sverif -- --ignored` output of today:

```
test direct_sum_never_gives_ok_with_nan ... FAILED   (Ok(()) with NaN in out)
test finite_extreme_strengths_never_give_ok_with_nan ... FAILED   (Ok(()) with NaN in out)
test finite_extreme_strengths_never_give_ok_with_nan_f32 ... FAILED   (Ok(()) with NaN in out)
test very_large_point_matches_direct_sum ... FAILED   (0.1236+0.9923i against -0.3379-0.9412i)
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 27 filtered out
```

SVERIF: C 2026-12-26 07c5ea14ddb22798dae0b3c65b364e6f3db5728c
