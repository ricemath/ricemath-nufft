# Choose arbitrary frequencies

Call `nufft3` when the frequencies are not regular integer modes.
This is a type 3 transform. The output follows the target order.

```rust
use ricemath_nufft::{Complex, Sign, nufft3, nufft3_scratch_len};
fn main() -> Result<(), ricemath_nufft::Error> {
    let points = [[0.0_f64], [1.0]]; // seconds
    let targets = [[0.0], [0.5]]; // radians per second
    let strengths = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)]; // volts
    let eps = 1e-9;
    let mut out = [Complex::ZERO; 2];
    let mut scratch = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, eps)?];
    nufft3(&points, &strengths, &targets, Sign::Plus, eps, &mut out, &mut scratch)?;
    for value in out { println!("{:.6} {:+.6}i volt", value.re, value.im); }
    Ok(())
}
```

Python uses the same units and prints the same result:

```python
from pyrmathnufft import nufft3
points = [0.0, 1.0]  # seconds; dimension=1 is the default
out = nufft3(points, [1.0, 2.0], [0.0, 0.5], sign=1, eps=1e-9)
for value in out:
    print(f"{value.real:.6f} {value.imag:+.6f}i volt")
```

```text
3.000000 +0.000000i volt
2.755165 +0.958851i volt
```

## Inputs

| Name | Unit | Range | Outside it |
|---|---|---|---|
| points | second | Finite coordinates; dimension 1, 2 or 3 | Input error |
| strengths | volt | One finite complex value per point | Length or input error |
| targets | radian/second | Finite; same dimension as points | Input or overflow error |
| out | volt | One cell per target | Length error |
| sign | none | Rust Plus or Minus; Python 1 or -1 | Python input error |
| eps | none | [1e-12, 0.1] for f64; [1e-5, 0.1] for f32 | Input error |
| scratch | complex cells | At least the scratch-length result | Length error |

## Errors

Rust returns `Error::Length`, `Error::InvalidInput` or `Error::Overflow`.
Fix the named input or buffer. For overflow, reduce sizes or input magnitudes.
Python raises `NufftError` or `NufftOverflowError`. Do not use failed results.

## Pitfalls

Coordinates are not reduced modulo a period. The phase is `dot(point, target)`.
Convert cycles per second to radians per second before this call.
Rust uses arrays with dimension 1, 2 or 3. Empty targets give empty output.
Use f64 for the shown tolerance. For f32, choose eps at least 1e-5.
Scratch lengths count complex cells, not bytes. Python creates its buffers.

## Related

See [nufft3](../pages/functions.md#nufft3), [the related guide](transform-uneven-samples.md),
[uncertainty](numbers-with-an-uncertainty.md) and [all guides](index.md).
Limits and conventions: [specification](../../spec/nufft3.yaml).
