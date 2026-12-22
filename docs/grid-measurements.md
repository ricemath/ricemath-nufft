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

A separate release run measures larger grids against the direct sum.
It uses 37 points, f64, the plus sign, and epsilon 1e-12.
Coordinate a of point j is `3 sin(0.37 j + 0.9 a)`.
Input j is `sin(0.73 j) + i cos(0.91 j)`.
Both indices start at zero. Modes rise. The last axis varies fastest.
The error is the L2 norm of the difference divided by the direct result norm.

| Type | Shape | Relative L2 error |
|---|---|---|
| 1 | [65, 97] | 7.198802e-15 |
| 2 | [65, 97] | 1.059458e-13 |
| 1 | [17, 19, 21] | 2.627333e-15 |
| 2 | [17, 19, 21] | 3.104778e-15 |
