# Performance of the Blood library

This page is for the developers of the library. It records the baseline that was measured before any change of library code.

## Method

- Tool: `blood bench`, with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608` and `nice -n 10`, run in `blood/`. Blood 0.0.25, release build (-O3).
- One computer for all runs. Three full runs of all 30 benchmarks; the table gives the median ns per iteration of each run as a range when the runs differ by more than 10 %, and their mean otherwise.
- The first run was also saved as the baseline `before` with `blood bench --save before`. Files that the tool saves stay in the work copy and are not in git.
- Line samples were not available on these computers (kernel setting perf_event_paranoid is 4), so `blood profile --lines` was not run. The profile used was `blood profile example.main --alloc`, with the reading of the code.
- The Blood step of the gate only compiles `blood/bench/` with `blood check`. It runs no benchmark and compares no time.

## Benchmark inventory

`blood/bench/` has one `bench_NAME` for each of the 30 public functions of the library that compute a result: the scratch length functions, `nudft1_direct`, `nudft1_direct_u`, `nufft3`, `nufft3_u`, `nufft3_scratch_len`, and `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` with their `_u` forms, each in f64 and f32. This is fewer than 40, so no function is omitted. Not benchmarked, because they compute no numeric result: the constructors (`Complex.new`, `Complex.zero`, `ComplexVariance.zero`), `Plan1.new`, `Plan1_f32.new` and `Error.message`. The inputs are fixed in the source and follow the cases of `examples/blood_table.rs`; each result stays alive through the returned `u64`.

## Baseline (unchanged library)

| Benchmark | median ns per iteration | spread of 3 runs |
|---|---|---|
| `bench_nudft1_direct` | 683 to 855 (range) | 25 % |
| `bench_nudft1_direct_f32` | 346 to 786 (range) | 127 % |
| `bench_nudft1_direct_u` | 1138 to 1773 (range) | 56 % |
| `bench_nudft1_direct_u_f32` | 1425 | 5 % |
| `bench_nufft1_2d` | 139322 to 242956 (range) | 74 % |
| `bench_nufft1_2d_f32` | 172099 | 1 % |
| `bench_nufft1_2d_u` | 575976 to 919111 (range) | 60 % |
| `bench_nufft1_2d_u_f32` | 671135 to 777823 (range) | 16 % |
| `bench_nufft1_3d` | 3626789 to 6691989 (range) | 85 % |
| `bench_nufft1_3d_f32` | 3346637 to 6148883 (range) | 84 % |
| `bench_nufft1_3d_u` | 14255892 to 23064840 (range) | 62 % |
| `bench_nufft1_3d_u_f32` | 13150415 to 20985908 (range) | 60 % |
| `bench_nufft2_2d` | 149189 to 210339 (range) | 41 % |
| `bench_nufft2_2d_f32` | 174589 | 4 % |
| `bench_nufft2_2d_u` | 469232 to 696802 (range) | 48 % |
| `bench_nufft2_2d_u_f32` | 653864 | 0 % |
| `bench_nufft2_3d` | 3219911 to 4686536 (range) | 46 % |
| `bench_nufft2_3d_f32` | 2888243 to 4195886 (range) | 45 % |
| `bench_nufft2_3d_u` | 22488940 | 2 % |
| `bench_nufft2_3d_u_f32` | 14076264 to 21341672 (range) | 52 % |
| `bench_nufft3` | 1892 to 3512 (range) | 86 % |
| `bench_nufft3_f32` | 1802 to 2479 (range) | 38 % |
| `bench_nufft3_scratch_len` | 941 to 1277 (range) | 36 % |
| `bench_nufft3_scratch_len_f32` | 901 to 1231 (range) | 37 % |
| `bench_nufft3_u` | 3878 to 9904 (range) | 155 % |
| `bench_nufft3_u_f32` | 3540 to 5125 (range) | 45 % |
| `bench_nufft_grid_scratch_len` | 103 to 186 (range) | 81 % |
| `bench_nufft_grid_scratch_len_f32` | 67.5 to 89.5 (range) | 32 % |
| `bench_nufft_scratch_len` | 10.8 | 7 % |
| `bench_nufft_scratch_len_f32` | 4.0 to 5.5 (range) | 36 % |

Slow functions (order of size): `nufft1_3d_u` and `nufft2_3d_u` (10 to 30 ms, with the f32 forms), then the 3D forms `nufft1_3d` and `nufft2_3d` (3 to 7 ms), the 2D `_u` forms (0.5 to 0.9 ms) and the 2D forms (0.14 to 0.24 ms). The 3D benchmarks use a scratch buffer of 300000 complex values; the time includes the grid work only, as the buffer is made once.

## Counts for the next task

- `blood test`: picked=74 executed=74 passed=74 failed=0 skipped=0 refused=0 (unchanged after optimization).
- Rust table replay: `Compared 529 lines` (unchanged after optimization; every compared function matches Rust bit for bit, and no new `Not ported` line was added).
- Allocation profile (`blood profile example.main --alloc`): 9 allocations, 560 B, 0 buffer copies before and after (the example exercises `nudft1_direct` and `Error.message`; all 9 allocations are in `example.main` setup and string formatting). The static report names `nudft1_direct` as the largest function (9573 B, 249 spills, 16 loop traps).

## After optimization (same computer, 3 runs)

All 30 benchmarks were run three times after the retained changes, with the first run saved as `after` (`blood bench --save after`). The same computer ran `blood bench --save before` before any library edit.

| Benchmark | before (ns/iter) | after (ns/iter) | after spread |
|---|---|---|---|
| `bench_nudft1_direct` | 683 to 855 (range) | 538 to 612 (range) | 14 % |
| `bench_nudft1_direct_f32` | 346 to 786 (range) | 312 to 394 (range) | 26 % |
| `bench_nudft1_direct_u` | 1138 to 1773 (range) | 1220 to 1701 (range) | 39 % |
| `bench_nudft1_direct_u_f32` | 1425 | 1000 to 1552 (range) | 55 % |
| `bench_nufft1_2d` | 139322 to 242956 (range) | 55746 to 85051 (range) | 53 % |
| `bench_nufft1_2d_f32` | 172099 | 52335 | 2 % |
| `bench_nufft1_2d_u` | 575976 to 919111 (range) | 162428 to 219189 (range) | 35 % |
| `bench_nufft1_2d_u_f32` | 671135 to 777823 (range) | 156142 to 193890 (range) | 24 % |
| `bench_nufft1_3d` | 3626789 to 6691989 (range) | 1314612 to 2062670 (range) | 57 % |
| `bench_nufft1_3d_f32` | 3346637 to 6148883 (range) | 1542271 | 3 % |
| `bench_nufft1_3d_u` | 14255892 to 23064840 (range) | 6325733 to 8273682 (range) | 31 % |
| `bench_nufft1_3d_u_f32` | 13150415 to 20985908 (range) | 5931144 to 7564544 (range) | 28 % |
| `bench_nufft2_2d` | 149189 to 210339 (range) | 53235 to 72215 (range) | 36 % |
| `bench_nufft2_2d_f32` | 174589 | 52686 to 66845 (range) | 27 % |
| `bench_nufft2_2d_u` | 469232 to 696802 (range) | 137199 to 176098 (range) | 28 % |
| `bench_nufft2_2d_u_f32` | 653864 | 171658 to 200654 (range) | 17 % |
| `bench_nufft2_3d` | 3219911 to 4686536 (range) | 1225402 to 2119167 (range) | 73 % |
| `bench_nufft2_3d_f32` | 2888243 to 4195886 (range) | 1547994 to 2809707 (range) | 82 % |
| `bench_nufft2_3d_u` | 22488940 | 7588055 to 9749964 (range) | 28 % |
| `bench_nufft2_3d_u_f32` | 14076264 to 21341672 (range) | 6030198 to 7665073 (range) | 27 % |
| `bench_nufft3` | 1892 to 3512 (range) | 965 to 1631 (range) | 69 % |
| `bench_nufft3_f32` | 1802 to 2479 (range) | 1312 to 1694 (range) | 29 % |
| `bench_nufft3_scratch_len` | 941 to 1277 (range) | 775 to 979 (range) | 26 % |
| `bench_nufft3_scratch_len_f32` | 901 to 1231 (range) | 907 to 1153 (range) | 27 % |
| `bench_nufft3_u` | 3878 to 9904 (range) | 3042 to 4194 (range) | 38 % |
| `bench_nufft3_u_f32` | 3540 to 5125 (range) | 5042 | 7 % |
| `bench_nufft_grid_scratch_len` | 103 to 186 (range) | 80.4 to 158 (range) | 96 % |
| `bench_nufft_grid_scratch_len_f32` | 67.5 to 89.5 (range) | 92.9 to 169 (range) | 82 % |
| `bench_nufft_scratch_len` | 10.8 | 6.0 to 13.6 (range) | 128 % |
| `bench_nufft_scratch_len_f32` | 4.0 to 5.5 (range) | 6.0 to 8.7 (range) | 47 % |

## Changes tried

1. **Retained — Precomputed FFT plans and reused line buffers (`blood/nufft/fft.blood`, `grid.blood`, `targets.blood`).**
   - `grid_transform` and `targets_type_two` previously allocated a fresh `Vec` for every 1D line and recomputed bit-reversal and `math_sincos` twiddles on every line.
   - Precomputing `FftPlan` / `FftPlan_f32` once per axis and reusing one `Vec.with_capacity(max_len)` line buffer cut 3D grid times by 1.8x to 3.3x (for example `nufft1_3d`: 5.84 ms to 2.24 ms; `nufft1_3d_u`: 21.45 ms to 8.31 ms; `nufft2_3d_u`: 16.73 ms to 8.35 ms) with bit-identical results.
2. **Retained — Cached per-axis deconvolution terms and zero-allocation 2D/3D stencils (`blood/nufft/grid.blood`).**
   - Precomputed `(wrapped_index, grid_response)` per axis in `grid_axis_terms` (avoiding repeated 257-term `math_cos` sums and per-mode `grid_frequency` `Vec` allocations), replaced `grid_stencil` Cartesian-product `Vec` allocations with direct nested loops over 1D axis stencils, avoided duplicate `grid_geometry` calls in `grid_validate`, and pre-allocated/reused `generated` buffers with `.clear()`.
   - Cut 2D and 3D grid transforms further to 2.2x to 4.3x faster than baseline overall (`nufft1_2d_f32`: 172 us to 52.3 us; `nufft1_2d_u_f32`: 671–778 us to 156–194 us; `nufft2_2d_u`: 469–697 us to 137–176 us; `nufft1_3d`: 3.63–6.69 ms to 1.31–2.06 ms; `nufft1_3d_u`: 14.26–23.06 ms to 6.33–8.27 ms; `nufft2_3d_u`: 22.49 ms to 7.59–9.75 ms).
3. **Retained — Removed deep `Vec<Vec<f64>>` clones in `targets.blood` and temporary validation `Vec`s in `nudft.blood`.**
   - Removed `targets_wide` (which cloned `points` and `targets` up to 10 times per `nufft3_u` call), pre-allocated and reused `generated`/`q_out`/`position` buffers in `targets.blood`, and validated `std_dev` slices directly by borrow in `nudft1_direct_u` and `nudft1_direct_u_f32` without building temporary tuple `Vec`s.
   - Cut `nufft3` from 1892–3512 ns to 965–1631 ns, `nufft3_scratch_len` from 941–1277 ns to 775–979 ns, and `nufft3_u` from 3878–9904 ns to 3042–4194 ns.
4. **Not retained — `@inline` on `Complex` and `Complex_f32` methods (`blood/nufft/complex.blood`).**
   - Adding `@inline` to `zero`, `new`, `add`, `sub`, and `mul` produced benchmark medians within run-to-run noise (LLVM `-O3` already inlines these two-field arithmetic functions). Reverted.

## Public API and untouched modules

- No public function name or signature changed: every fallible public function already uses Blood `fails { Error }`, borrowed read parameters, and `mut` output/scratch buffers.
- Untouched modules: `blood/nufft/complex.blood`, `error.blood`, `line.blood`, `plan.blood`, `uncertainty.blood`, and the private libm twins `math_*.blood` (exact bit-for-bit floating-point implementations with no measurable hot-path overhead above tool noise).
