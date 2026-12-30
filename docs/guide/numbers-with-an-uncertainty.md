# Numbers with an uncertainty

## A plain call

`nufft1` turns values measured at scattered points into evenly spaced Fourier modes. You give points, strengths, a sign and an accuracy. You get one complex number for each mode.

```rust
nufft1(&points, &strengths, Sign::Minus, eps, &mut out, &mut scratch)?;
```

## Without uncertainty nothing changes

The plain call never changes. The `_u` calls (`nufft1_u`, `nufft2_u`, `nufft3_u` and the grid forms) are extra calls. They return the same values, bit for bit, and add a variance for each output.

Give `std_dev` 0 for every input and you get the plain values and a variance of 0.

## The form of this library

Each `_u` call takes a `std_dev` argument beside the data. It holds one standard deviation for each input, or one item for all inputs:

- `std_dev.strengths`: the standard deviation of the real part and of the imaginary part of each strength (or mode, for type 2).
- `std_dev.points`: the standard deviation of each point position, in radians.

The call writes a `variance` array. Each item holds the variance of the real part, the variance of the imaginary part, and their covariance. The square root of a variance is a standard deviation.

### When to use it

Use a `_u` call when your strengths or positions are measured values with errors, and you must state how sure each output is.

### What `std_dev` means

`std_dev` is the standard deviation of a number: the typical size of its error. A reading of 2.0 with `std_dev` 0.1 is "2.0, give or take 0.1". All errors are independent of each other.

`std_dev` 0 is an exact number. It adds nothing to the variance.

## One example

Three readings at three times. Each strength is known to 0.1 in both parts. The positions are exact. The plain call and the call with uncertainty give the same values.

```rust
let std_dev = InputStdDev {
    strengths: &[Complex::new(0.1, 0.1)], // one item for all strengths
    points: &[0.0],                       // exact positions
};
nufft1_u(&points, &strengths, std_dev, Sign::Minus, eps, &mut out, &mut variance, &mut scratch)?;
```

The program is `examples/uncertainty_guide.rs`. The gate runs it and compares its output with this block:

<!-- guide-output:begin -->
```text
plain:
  mode 0: -1.3844 +4.2698i
  mode 1: 6.0000 +0.0000i
  mode 2: -1.3844 -4.2698i
same values with std_dev 0: true
variance with std_dev 0: true
with uncertainty:
  mode 0: -1.3844 +4.2698i, std_dev 0.1732 and 0.1732
  mode 1: 6.0000 +0.0000i, std_dev 0.1732 and 0.1732
  mode 2: -1.3844 -4.2698i, std_dev 0.1732 and 0.1732
```
<!-- guide-output:end -->

The result 0.1732 is `0.1 * sqrt(3)`: three independent strengths of weight 1 add their variances.

### Other languages

These folders have the uncertain call. The gate does not run these snippets. They only show the form.

- Go: `nufft.Nufft1U(points, strengths, stdDev, sign, eps, out, variance, scratch)`.
- Python: `nufft1(points, strengths, size, std_dev=..., point_std_dev=...)` returns `(values, variances)`.
- C: `rm_nufft_nufft1_u`; Fortran: `rm_nufft_nufft1_u`; PHP: `nufft1_u`.

Other language folders do not have it now, and this page does not name them.

## Errors, warnings and unavailable results

- A wrong `std_dev` (negative, not finite, wrong length) returns an error that names `std_dev`. The outputs stay unchanged.
- A wrong `variance` length returns an error that names `variance`.
- The library gives no warning and no "unavailable" value. A result is a value or an error.

## Inputs that depend on each other

The method assumes independent errors. Correlated inputs are not supported: the variance is then wrong. The covariance in the output is only between the real and imaginary part of one output.

## The method is first order

- Strengths: the transform is linear, so their part of the variance is exact.
- Positions: the part of the positions uses the first derivative. It is correct when `abs(k) * std_dev.points[j]` is small compared with 1. The library does not check this.

The settings `eps` and the choice of points are not uncertain: `eps` is a bound you choose. The input `std_dev` values are measured numbers that you supply.
