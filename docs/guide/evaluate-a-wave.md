# Evaluate a wave

Call `nufft2` to evaluate a Fourier series at chosen positions.
This is a type 2 transform. It sums modes without normalization.

```rust
use ricemath_nufft::{Complex, Sign, nufft2, nufft_scratch_len};
fn main() -> Result<(), ricemath_nufft::Error> {
    let points = [0.0_f64, 1.0]; // radians
    let modes = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0),
                 Complex::new(1.0, 0.0)]; // volts, modes -1, 0, 1
    let eps = 1e-9;
    let mut out = [Complex::ZERO; 2];
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(modes.len(), eps)?];
    nufft2(&points, &modes, Sign::Plus, eps, &mut out, &mut scratch)?;
    for value in out { println!("{:.6} volt", value.re); }
    Ok(())
}
```

Python uses the same units and prints the same result:

```python
from pyrmathnufft import nufft2
points = [0.0, 1.0]  # radians
out = nufft2(points, [1.0, 2.0, 1.0], sign=1, eps=1e-9)
for value in out:
    print(f"{value.real:.6f} volt")
```

```text
4.000000 volt
3.080605 volt
```

## Inputs

| Name | Unit | Range | Outside it |
|---|---|---|---|
| points | radian | Finite angles; reduced modulo 2 pi in fast calls | Input error |
| modes | volt | Nonempty finite complex array in rising order | Length or input error |
| out | volt | One cell per point | Length error |
| sign | none | Rust Plus or Minus; Python 1 or -1 | Python input error |
| eps | none | [1e-12, 0.1] for f64; [1e-5, 0.1] for f32 | Input error |
| scratch | complex cells | At least the scratch-length result | Length error |

## Errors

Rust returns `Error::Length`, `Error::InvalidInput` or `Error::Overflow`.
Fix the named input or buffer. For overflow, reduce sizes or input magnitudes.
Python raises `NufftError` or `NufftOverflowError`. Do not use failed results.

## Pitfalls

An empty point list gives an empty output. Empty modes are an error.
Type 2 is not the inverse of type 1 at arbitrary points.
Divide by a normalization only when your model requires it.
Use f64 for the shown tolerance. For f32, choose eps at least 1e-5.
Scratch lengths count complex cells, not bytes. Python creates its buffers.

## Related

See [nufft2](../pages/functions.md#nufft2), [the related guide](transform-uneven-samples.md),
[uncertainty](numbers-with-an-uncertainty.md) and [all guides](index.md).
Limits and conventions: [specification](../../spec/nufft2.yaml).
