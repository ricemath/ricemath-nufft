# Benchmarks

## Type 1 in one dimension (nufft1)

Method: cargo test --release --test nufft_bench -- --ignored --nocapture. The test makes random points in [-3, 3) and random strengths from a fixed seed, runs nufft1 five times at eps = 1e-6, and prints the mean time of one call.

| Points | Modes | Time before (s per call) | Time after (s per call) |
|---|---|---|---|
| 100 000 | 1 024 | 0.0906 | 0.1118 (same code, no change made) |
| 1 000 000 | 4 096 | 0.8084 | 0.9485 (same code, no change made) |

The goal was at least 2 times faster. A hoisted product in the node loop of response gave the same time within noise and was reverted. No faster version is in the code yet. The time after is measured on the unchanged code, so the 2 times goal is not met.
