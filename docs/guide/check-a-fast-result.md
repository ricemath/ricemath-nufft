# Check a fast result

Compare `nufft1` with `nudft1_direct` on a small input.
The direct sum checks the fast method without its grid approximation.

```rust
use ricemath_nufft::{Complex, Sign, nudft1_direct, nufft1, nufft_scratch_len};
fn main() -> Result<(), ricemath_nufft::Error> {
    let points = [0.0_f64, 0.5]; // radians
    let strengths = [Complex::new(1.0, 0.0); 2]; // volts
    let eps = 1e-9;
    let mut fast = [Complex::ZERO; 3];
    let mut direct = [Complex::ZERO; 3];
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(fast.len(), eps)?];
    nufft1(&points, &strengths, Sign::Plus, eps, &mut fast, &mut scratch)?;
    nudft1_direct(&points, &strengths, Sign::Plus, &mut direct)?;
    let agree = fast.iter().zip(direct).all(|(a, b)|
        (a.re - b.re).abs() < 1e-8 && (a.im - b.im).abs() < 1e-8);
    println!("agreement within 0.00000001 volt: {agree}");
    Ok(())
}
```

Python uses the same units and prints the same result:

```python
from pyrmathnufft import nudft1_direct, nufft1
points, strengths = [0.0, 0.5], [1.0, 1.0]  # radians, volts
fast = nufft1(points, strengths, 3, sign=1, eps=1e-9)
direct = nudft1_direct(points, strengths, 3, sign=1)
agree = all(abs(a.real - b.real) < 1e-8 and abs(a.imag - b.imag) < 1e-8
            for a, b in zip(fast, direct))
print(f"agreement within 0.00000001 volt: {str(agree).lower()}")
```

```text
agreement within 0.00000001 volt: true
```

## Inputs

| Name | Unit | Range | Outside it |
|---|---|---|---|
| points | radian | Finite angles; reduced modulo 2 pi in fast calls | Input error |
| strengths | volt | One finite complex value per point | Length or input error |
| fast, direct | volt | Same nonzero mode count, at most 2^32 - 1 | Length or overflow error |
| sign | none | Rust Plus or Minus; Python 1 or -1 | Python input error |
| eps | none | [1e-12, 0.1] for f64; [1e-5, 0.1] for f32 | Input error |
| scratch | complex cells | At least the scratch-length result | Length error |

## Errors

Rust returns `Error::Length`, `Error::InvalidInput` or `Error::Overflow`.
Fix the named input or buffer. For overflow, reduce sizes or input magnitudes.
Python raises `NufftError` or `NufftOverflowError`. Do not use failed results.

## Pitfalls

The example uses an absolute comparison for these voltages, not a general error bound.
Use the same mode count, sign and order in both calls.
Empty sources give zeros. The direct sum takes points times modes work.
Use f64 for the shown tolerance. For f32, choose eps at least 1e-5.
Scratch lengths count complex cells, not bytes. Python creates its buffers.

## Related

See [nudft1_direct](../pages/functions.md#nudft1_direct), [the related guide](transform-uneven-samples.md),
[uncertainty](numbers-with-an-uncertainty.md) and [all guides](index.md).
Limits and conventions: [specification](../../spec/nufft1.yaml).
