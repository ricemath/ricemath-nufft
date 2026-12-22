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

- `nufft_grid_scratch_len`, `GridStdDev`
- `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` and their `_u` forms

- `nufft_scratch_len`, `nufft1`, `nufft2`, `nufft1_u`, `nufft2_u`, `nudft2_direct`
- `nudft1_direct`, `nudft1_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `InputStdDev` and `Sign`

## Limits

No GPU, no threads, no derivatives with respect to the inputs for optimisers. Each library has its own private FFT: no library of this family depends on another. Lomb-Scargle is in `ricemath-spectral-est`.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.
