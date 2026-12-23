# Worker notes demand-91ef3ce6
- Plan: fix review finding (src/plan.rs outside allowed paths) by reverting it if not needed; then compute twiddles/nodes once in fft/line/grid, bit-exact test vs old copy, benchmark, docs.
- Turn budget 15; start editing early.
- Finding: src/plan.rs is inherited from another row (not in this row's needs); lib.rs mod plan also references it; reported, not changed. Hot path: spread kernel exp/sqrt per stencil entry; response cos 257 per mode.
- Measured unchanged code: 0.1118 s and 0.9485 s. No bit-exact speed-up found in the time left; stopping with PARTIAL.
