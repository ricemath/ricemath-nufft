# Benchmarks

## Type 1 in one dimension (nufft1)

Method: `cargo test --release --test nufft_bench -- --ignored --nocapture`. The test makes random points in [-3, 3) and random strengths from a fixed seed, runs nufft1 five times at eps = 1e-6, and prints the mean time of one call. The "before" code is the commit before the change that computes each quadrature node once per call and uses integer cell indexes in the stencil. The "after" code is the branch head. Both were timed in turn on the same machine, three separate runs each. The table gives the mean of the three runs.

| Points | Modes | Time before (s per call) | Time after (s per call) | Factor |
|---|---|---|---|---|
| 1 000 | 4 096 | 0.0240 | 0.0243 | 0.99 |
| 100 000 | 1 024 | 0.0895 | 0.0723 | 1.24 |

The goal was at least 2 times faster for the first case. It is not met: the measured factor is 0.99, so the first case shows no gain within the noise of this machine. The second case gains 1.24 times. The change saves node work that is repeated for each output mode, and with 1 024 modes that saving is a small part of a call that is mostly spreading the 100 000 points.
