# Performance of the Blood library

This page is for the developers of the library. It gives the before-and-after benchmark results for the native Blood package on one computer.

## Environment

- Compiler: `blood 0.0.25 (store vintage #e480e909)`, release build (`-O3`).
- Operating system: Linux 7.0.0-44-generic (Ubuntu 26.04.1 LTS).
- Processor architecture: `x86_64`.
- Line samples were not available on these computers (kernel setting `perf_event_paranoid` is 4), so `blood profile --lines` was not run. We used `blood bench` (three runs each before and after), `blood profile example.main --alloc`, and code reading.

## How to run the benchmarks

Run all `blood` commands offline with the same memory limit and priority as the Blood gate step:

```sh
cd blood
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --save before
```

After editing the library, run the comparison and save the new baseline at least two times:

```sh
cd blood
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --compare before
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --save after
```

Files saved by `blood bench` live under `blood/.blood/` and stay out of git (`.gitignore` excludes `/blood/.blood/` and `/blood/*/.blood/`). Note that `blood bench --compare before` checks the returned `u64` accumulator across `while b.step()`, which changes when adaptive iteration counts change with speed; the median timing table is still printed.

To inspect heap allocations on the example program:

```sh
cd blood
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood profile example.main --alloc
```

The Blood step of the gate compiles `blood/bench/` with `blood check`. It runs no benchmark and checks no time limit.

## Benchmark inventory

`blood/bench/` has one `bench_NAME` for each of the 30 public functions of the library that compute a result: the scratch length functions, `nudft1_direct`, `nudft1_direct_u`, `nufft3`, `nufft3_u`, `nufft3_scratch_len`, and `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` with their `_u` forms, each in f64 and f32. This is fewer than 40, so no public computing function is omitted. Not benchmarked, because they compute no numeric result: the constructors (`Complex.new`, `Complex.zero`, `ComplexVariance.zero`), `Plan1.new`, `Plan1_f32.new` and `Error.message`. The inputs are fixed in the source and follow the cases of `examples/blood_table.rs`; each result stays alive through the returned `u64`.

## Before and after (same computer, 3 runs each)

The `before` baseline was measured on the unchanged library (`blood/nufft/` before optimization) with `blood bench --save before` plus two extra runs. The `after` values were measured on the final library with `blood bench --compare before` (three runs) and `blood bench --save after`. When repeated runs of the same code differ by more than 10 %, the table gives the min-to-max range of run medians; otherwise it gives their mean.

| Benchmark | before (ns/iter) | before spread | after (ns/iter) | after spread | speedup (before/after) |
|---|---|---|---|---|---|
| `bench_nudft1_direct` | 637 to 1167 (range) | 83 % | 633 to 819 (range) | 29 % | 1.13x |
| `bench_nudft1_direct_f32` | 426 to 606 (range) | 42 % | 362 to 654 (range) | 80 % | 0.93x |
| `bench_nudft1_direct_u` | 1906 to 3053 (range) | 60 % | 1400 to 2143 (range) | 53 % | 1.36x |
| `bench_nudft1_direct_u_f32` | 2046 to 3125 (range) | 53 % | 1057 to 2248 (range) | 113 % | 1.47x |
| `bench_nufft1_2d` | 246750 to 454397 (range) | 84 % | 93909 to 117834 (range) | 25 % | 3.16x |
| `bench_nufft1_2d_f32` | 232028 to 272295 (range) | 17 % | 89788 | 8 % | 2.75x |
| `bench_nufft1_2d_u` | 921867 | 7 % | 160963 to 295400 (range) | 84 % | 3.75x |
| `bench_nufft1_2d_u_f32` | 596550 to 1173620 (range) | 97 % | 260035 to 334822 (range) | 29 % | 2.92x |
| `bench_nufft1_3d` | 5500274 to 6143774 (range) | 12 % | 1339255 to 2217752 (range) | 66 % | 3.02x |
| `bench_nufft1_3d_f32` | 4934323 to 7578092 (range) | 54 % | 1288916 to 2186361 (range) | 70 % | 3.33x |
| `bench_nufft1_3d_u` | 27886999 to 30998585 (range) | 11 % | 11522465 | 3 % | 2.58x |
| `bench_nufft1_3d_u_f32` | 26878682 to 29898929 (range) | 11 % | 10465010 to 13696549 (range) | 31 % | 2.45x |
| `bench_nufft2_2d` | 175734 to 247148 (range) | 41 % | 70314 to 93899 (range) | 34 % | 2.52x |
| `bench_nufft2_2d_f32` | 213422 to 248094 (range) | 16 % | 56970 to 91508 (range) | 61 % | 3.28x |
| `bench_nufft2_2d_u` | 860632 to 951707 (range) | 11 % | 246064 to 336584 (range) | 37 % | 3.16x |
| `bench_nufft2_2d_u_f32` | 844527 to 934307 (range) | 11 % | 137114 to 291478 (range) | 113 % | 4.15x |
| `bench_nufft2_3d` | 6077715 | 7 % | 1907976 to 2165487 (range) | 13 % | 2.96x |
| `bench_nufft2_3d_f32` | 5466875 to 6492185 (range) | 19 % | 2161032 | 6 % | 2.75x |
| `bench_nufft2_3d_u` | 30413791 | 8 % | 10741894 to 13792066 (range) | 28 % | 2.56x |
| `bench_nufft2_3d_u_f32` | 25189416 to 29622617 (range) | 18 % | 7828085 to 13113764 (range) | 68 % | 2.54x |
| `bench_nufft3` | 1638 to 3093 (range) | 89 % | 1239 to 2292 (range) | 85 % | 1.29x |
| `bench_nufft3_f32` | 2721 | 10 % | 2215 to 2927 (range) | 32 % | 1.02x |
| `bench_nufft3_scratch_len` | 1084 to 1942 (range) | 79 % | 1081 to 1211 (range) | 12 % | 1.40x |
| `bench_nufft3_scratch_len_f32` | 1822 to 2242 (range) | 23 % | 915 to 1705 (range) | 86 % | 1.37x |
| `bench_nufft3_u` | 7020 to 10478 (range) | 49 % | 2466 to 3820 (range) | 55 % | 2.55x |
| `bench_nufft3_u_f32` | 7171 to 10869 (range) | 52 % | 3895 to 6745 (range) | 73 % | 1.60x |
| `bench_nufft_grid_scratch_len` | 92.8 to 162 (range) | 75 % | 126 to 199 (range) | 58 % | 0.83x |
| `bench_nufft_grid_scratch_len_f32` | 125 to 139 (range) | 12 % | 111 to 152 (range) | 36 % | 0.97x |
| `bench_nufft_scratch_len` | 7.43 to 19.2 (range) | 158 % | 6.40 to 8.45 (range) | 32 % | 1.93x |
| `bench_nufft_scratch_len_f32` | 5.43 to 18.2 (range) | 236 % | 5.75 to 9.16 (range) | 59 % | 1.41x |

The 3D benchmarks use a scratch buffer of 300000 complex values; the time covers the grid work only, as the buffer is made once.

## Changes tried

1. **Retained — Precomputed FFT plans and reused line buffers (`blood/nufft/fft.blood`, `grid.blood`, `targets.blood`).**
   - `grid_transform` and `targets_type_two` previously allocated a fresh `Vec` for each 1D line and recomputed bit-reversal and `math_sincos` twiddles on each line.
   - Precomputing `FftPlan` and `FftPlan_f32` once per axis and reusing one `Vec.with_capacity(max_len)` line buffer cut 3D grid times by 1.8x to 3.3x with bit-identical results.
2. **Retained — Cached per-axis deconvolution terms and zero-allocation 2D/3D stencils (`blood/nufft/grid.blood`).**
   - Precomputed `(wrapped_index, grid_response)` per axis in `grid_axis_terms` (avoiding repeated 257-term `math_cos` sums and per-mode `grid_frequency` `Vec` allocations), replaced `grid_stencil` Cartesian-product `Vec` allocations with nested loops over 1D axis stencils, avoided duplicate `grid_geometry` calls in `grid_validate`, and reused `generated` buffers with `.clear()`.
   - Together with change 1, this made all 2D and 3D grid transforms 2.45x to 4.15x faster than the unchanged library (`bench_nufft1_2d`: 3.16x, `bench_nufft1_2d_u`: 3.75x, `bench_nufft1_3d`: 3.02x, `bench_nufft1_3d_u`: 2.58x, `bench_nufft2_2d_u_f32`: 4.15x, `bench_nufft2_3d_u`: 2.56x).
3. **Retained — Removed deep `Vec<Vec<f64>>` clones in `targets.blood` and temporary validation `Vec`s in `nudft.blood`.**
   - Removed `targets_wide` (which cloned `points` and `targets` up to 10 times per `nufft3_u` call), pre-allocated and reused `generated`, `q_out` and `position` buffers in `targets.blood`, and validated `std_dev` slices directly by borrow in `nudft1_direct_u` and `nudft1_direct_u_f32`.
   - Made `bench_nufft3_u` 2.55x faster (7020–10478 ns to 2466–3820 ns) and `bench_nufft3_u_f32` 1.60x faster (7171–10869 ns to 3895–6745 ns).
4. **Not retained — `@inline` on `Complex` and `Complex_f32` methods (`blood/nufft/complex.blood`).**
   - Adding `@inline` to `zero`, `new`, `add`, `sub`, and `mul` gave medians within run-to-run noise because LLVM `-O3` already inlines these two-field arithmetic functions. Reverted.

## Functions with no gain above noise and clarity trade-offs

- **No gain above tool noise:** `bench_nudft1_direct` (637–1167 ns vs 633–819 ns), `bench_nudft1_direct_f32` (426–606 ns vs 362–654 ns), `bench_nufft3_f32` (2721 ns vs 2215–2927 ns), `bench_nufft_grid_scratch_len` (92.8–162 ns vs 126–199 ns), `bench_nufft_grid_scratch_len_f32` (125–139 ns vs 111–152 ns), `bench_nufft_scratch_len` (7.43–19.2 ns vs 6.40–8.45 ns), and `bench_nufft_scratch_len_f32` (5.43–18.2 ns vs 5.75–9.16 ns) all overlap within run-to-run spread. No code change was kept for a sub-noise difference.
- **Slower for clearer code:** none. No function was made slower for clearer code.

## Verification counts and allocation profile

- `blood test`: `picked=74 executed=74 passed=74 failed=0 skipped=0 refused=0` (unchanged after optimization).
- Rust table replay: `Compared 529 lines` (unchanged after optimization; every compared function matches Rust bit for bit, and no new `Not ported` line was added).
- Allocation profile (`blood profile example.main --alloc`): 9 allocations, 560 B, 0 buffer copies before and after (the example runs `nudft1_direct` and `Error.message`; all 9 allocations are in `example.main` setup and string formatting). The static report names `ricemath_nufft.nudft1_direct` as the largest function (9573 B, 249 spills, 16 loop traps).

## Public API and untouched modules

- No public function name or signature changed: every fallible public function already uses Blood `fails { Error }`, borrowed read parameters, and `mut` output/scratch buffers.
- Untouched modules: `blood/nufft/complex.blood`, `error.blood`, `line.blood`, `plan.blood`, `uncertainty.blood`, and the private libm twins `math_*.blood` (exact bit-for-bit floating-point implementations with no measurable hot-path overhead above tool noise). The cumulative parent size limit (3000 lines, 30 files) was not reached.
