# One-dimensional measurements

These times are reports, not pass conditions. The run uses one thread.
The points and complex values use a fixed seed. Each transform has 1,000,000
points and 1,000,000 rising modes. The type is f64. The tolerance is 1e-6.
The scratch grid has 2,097,152 complex elements. Buffer allocation is outside
the timed section.

| Transform | Time in seconds | Maximum sampled error divided by the L1 input scale |
|---|---:|---:|
| Type 1 | 16.411142 | 1.368612502e-13 |
| Type 2 | 18.436225 | 1.851147418e-13 |

Type 1 checks five modes against the direct sum. Type 2 checks five points.
These checks do not bound the error of every output at this size.
The regular tests check every output at smaller sizes for each supported decimal
tolerance and both signs. They check both the L1 input scale and relative L2 error.

Run the measurements with:

```sh
cargo test --offline --release --test line measure_million_points -- --ignored --nocapture --test-threads=1
```

Both measurement tests passed. Their combined run took 35.38 seconds.
No other transform library was run. There is no speed ratio to report.
Two- and three-dimensional transforms belong to later rows. They are not
implemented or measured by this row.

The project gate exited 0. Its last line was `GATE GREEN`.
The ten regular line tests passed in 2.31 seconds in the workspace run and
2.19 seconds in the no-default-features run. The gate also passed the seed tests,
nine doc tests, lint checks, fixture integrity, and the no_std target build.
