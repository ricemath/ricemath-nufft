# Grid measurements

These results are measurements, not pass conditions.
The timing run uses one thread, f64, release mode, and epsilon 1e-6.
It measures type 1 execution. It excludes buffer creation.
Each run has 1,000,000 points and eight modes on each axis.
For point index j, x is `(j * 0.6180339887498949) % (2 pi)`.
The second coordinate is `0.7 x - 1`. The third is `0.3 x + 0.5`.
Each strength is `0.7 - 0.2 i`.

| Dimensions | Shape | Seconds |
|---|---|---|
| 1 | [8] | 0.758094 |
| 2 | [8, 8] | 4.065597 |
| 3 | [8, 8, 8] | 27.976614 |

No other transform library was run. There is no speed ratio.
The mode count is small. These times do not measure a million modes.

The grid tests replay every two- and three-dimensional fixture in f64 and f32.
They test random shapes at every supported epsilon decade.
They also test shapes [19, 23] and [7, 9, 11] at the precision limits.
Both signs and both transform types agree with direct sums to 10 epsilon.
The limit applies to relative L2 error and to absolute error scaled by the
sum of the input amplitudes.
