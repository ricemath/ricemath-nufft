# Transform uneven samples

Call `nufft1` to turn readings at uneven positions into regular Fourier modes.
This is a type 1 transform. The sum has no normalization.

```rust
use ricemath_nufft::{Complex, Sign, nufft1, nufft_scratch_len};
fn main() -> Result<(), ricemath_nufft::Error> {
    let points = [0.0_f64, 0.5]; // radians
    let strengths = [Complex::new(1.0, 0.0); 2]; // volts
    let eps = 1e-9;
    let mut out = [Complex::ZERO; 3]; // modes -1, 0, 1
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(out.len(), eps)?];
    nufft1(&points, &strengths, Sign::Plus, eps, &mut out, &mut scratch)?;
    for value in out { println!("{:.6} {:+.6}i volt", value.re, value.im); }
    Ok(())
}
```

Python uses the same units and prints the same result:

```python
from pyrmathnufft import nufft1
points = [0.0, 0.5]  # radians
out = nufft1(points, [1.0, 1.0], 3, sign=1, eps=1e-9)
for value in out:
    print(f"{value.real:.6f} {value.imag:+.6f}i volt")
```

```text
1.877583 -0.479426i volt
2.000000 +0.000000i volt
1.877583 +0.479426i volt
```

## Inputs

| Name | Unit | Range | Outside it |
|---|---|---|---|
| points | radian | Finite angles; reduced modulo 2 pi in fast calls | Input error |
| strengths | volt | One finite complex value per point | Length or input error |
| out / Python modes | volt / count | Nonempty output; count at most 2^32 - 1 | Length or overflow error |
| sign | none | Rust Plus or Minus; Python 1 or -1 | Python input error |
| eps | none | [1e-12, 0.1] for f64; [1e-5, 0.1] for f32 | Input error |
| scratch | complex cells | At least the scratch-length result | Length error |

## Errors

Rust returns `Error::Length`, `Error::InvalidInput` or `Error::Overflow`.
Fix the named input or buffer. For overflow, reduce sizes or input magnitudes.
Python raises `NufftError` or `NufftOverflowError`. Do not use failed results.

## Pitfalls

Empty points with empty strengths give zero modes. An empty output is an error.
The modes rise from `-floor(n/2)`. Array index zero is not the zero mode.
Use f64 for the shown tolerance. For f32, choose eps at least 1e-5.
Scratch lengths count complex cells, not bytes. Python creates its buffers.

## Related

See [nufft1](../pages/functions.md#nufft1), [the related guide](evaluate-a-wave.md),
[uncertainty](numbers-with-an-uncertainty.md) and [all guides](index.md).
Limits and conventions: [specification](../../spec/nufft1.yaml).
