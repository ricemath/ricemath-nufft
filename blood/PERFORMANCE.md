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

- `blood test`: picked=74 executed=74 passed=74 failed=0 skipped=0 refused=0.
- The replay of the gate compares the library with the Rust table; its counts are unchanged because this task changes no library code.
- Allocation profile (`blood profile example.main --alloc`): 9 allocations, 560 B, 0 buffer copies. The static report names `nudft1_direct` as the largest function (9573 B, 249 spills, 16 loop traps).

## Changes tried

None. No library code was changed in this task.
