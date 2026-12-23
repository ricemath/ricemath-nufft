Start: fix remaining gate failures (batch_u C call, xll_nufft2_batch_u, lint exception count, replay.c clang-tidy).
- 2026-12-23T21:50:57Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-dd9a600cebaa4e3a8af38f185ca20552.md, excel-xll/tests/harness.c.
Fixed harness batch_u: uses Rising mode order (setup[3]=0). Harness 200 checks 0 failures under wine; cppcheck, clang-tidy clean. Done.
