# ricemath-nufft

Non-uniform fast Fourier transform of types 1, 2 and 3 in one, two and three dimensions for f32 and f64, to an error that you choose, with uncertainties of the values and of the sample positions. no_std, no allocation, bit-identical on every platform through libm.

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_nufft::{Complex, Sign, nudft1_direct};
let mut out = [Complex::ZERO; 3];
nudft1_direct(&[0.0, 0.5], &[Complex::new(1.0, 0.0); 2], Sign::Plus, &mut out).unwrap();
assert_eq!(out[1].re, 2.0);
```

## Functions

- `nufft3_scratch_len`, `nufft3`, `nufft3_u` for arbitrary targets in one to three dimensions.
  The uncertainty form takes `GridStdDev` and `(out, variance)`.

- `nufft_grid_scratch_len`, `GridStdDev`
- `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` and their `_u` forms
  The `_u` forms take `(out, variance)` as one output buffer pair.

- `nufft_scratch_len`, `nufft1`, `nufft2`, `nufft1_u`, `nufft2_u`, `nudft2_direct`
- `nudft1_direct`, `nudft1_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `InputStdDev` and `Sign`

## Limits

No GPU, no threads, no derivatives with respect to the inputs for optimisers. Each library has its own private FFT: no library of this family depends on another. Lomb-Scargle is in `ricemath-spectral-est`.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## Grid measurements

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
