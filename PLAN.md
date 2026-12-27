# PLAN: ricemath-nufft

Status: seeded. The seed holds the error type, `nudft1_direct`, `nudft1_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `InputStdDev` and `Sign`, the fixtures of every planned function and
the gate. The other functions come row by row. The crate is public at 0.1.0.

Non-uniform fast Fourier transform of types 1, 2 and 3 in one, two and three dimensions for f32 and f64, to an error that you choose, with uncertainties of the values and of the sample positions. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `nudft`: Sign, InputStdDev, nudft1_direct(points, strengths, sign, out), nudft1_direct_u(points, strengths, std_dev, sign, out, variance) (seed)
- `uncertainty`: ComplexVariance, Polar, polar(value, variance) (seed)
- `line`: nufft_scratch_len(..), nufft1(points: &[T], strengths, sign, eps, out, scratch), nufft2(points, modes, sign, eps, out, scratch), nufft1_u, nufft2_u, nudft2_direct
- `grid`: nufft1_2d, nufft2_2d, nufft1_3d, nufft2_3d (points: &[[T; D]], shape: [usize; D]) and their _u forms
- `targets`: nufft3(points: &[[T; D]], strengths, targets: &[[T; D]], sign, eps, out, scratch) for D = 1, 2, 3, nufft3_u
- `plan`: ModeOrder { Rising, Fft }, Plan1<'a, T> (borrows the memory of the caller; set_points one time, execute many times), nufft1_batch, nufft2_batch

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Limits of the scope

No GPU, no threads, no derivatives with respect to the inputs for optimisers. Each library has its own private FFT: no library of this family depends on another. Lomb-Scargle is in `ricemath-spectral-est`.

### Upstream calls that are out of scope

These calls of the libraries of this family have no function in this crate, and none is planned:

- Type 3 batch calls: `nufft3` takes one vector of strengths for each call.
- Spreading-only and interpolation-only calls (the grid step without the FFT).
- Plans for types 2 and 3 in 2 and 3 dimensions, and a `Plan1` object in C: the C library has `nufft1_batch` and `nufft2_batch`.
- Plans that own memory, and the guru interface with its set of options.
- Derivatives with respect to the inputs.

`Error::Write` is removed: no function takes a writer, so nothing built it.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Uncertainty

Uncertainty parameters (the same rule in every ricemath transform library):
- Each function `f` that takes measured samples gets a second function `f_u` in Rust, C, Go and other languages with no optional arguments. In Python, JavaScript, R, MATLAB and Perl the function `f` takes the optional argument `std_dev` (JavaScript `stdDev`) and then also returns the uncertainty of each output.
- `std_dev` holds one standard uncertainty for each sample, in the unit of the sample, or one value for all samples. Each value is finite and not negative; otherwise an input error names `std_dev`. For complex samples there is one value for the real part and one for the imaginary part. The errors of two samples are independent; the documents say so.
- For a complex output y the result is three numbers for each output: the variance of Re y, the variance of Im y, and their covariance. For a real output it is the standard uncertainty. A helper gives the standard uncertainty of the amplitude and the phase from the three numbers; at an output that is zero within its uncertainty it returns an error or a flag, not a number.
- For a linear transform y = A x these variances are exact, not an approximation: var(y_k) = sum over j of (A_kj std_dev_j)^2. Where a fast method exists (the squares of a Fourier kernel are a transform at twice the frequency), use it, and test it against the direct sum. For a function that is not linear use the first derivative, say so in the document, and test the result against a Monte Carlo run with a fixed seed.
- The value part of `f_u` has the same bits as `f`. A `std_dev` of zeros gives an uncertainty of zero.

## Conventions and measurements

Measure and report in docs/, not as pass conditions: the time for one million points at eps = 1e-6 in 1, 2 and 3 dimensions (the plan asked for at most 2 times FINUFFT on one thread), and the error at large sizes.

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator sums each definition with mpmath at 40 digits. No other NUFFT package makes a value.

## Rows

1. `NUFFT-LINE`: types 1 and 2 in one dimension with uncertainties
2. `NUFFT-GRID-2D-AND-3D`: types 1 and 2 in two and three dimensions with uncertainties
3. `NUFFT-TYPE-3`: type 3: from points to any frequencies in one, two and three dimensions
4. `NUFFT-PLANS-AND-BATCHES`: reuse of the points for many vectors, and the order of the modes
5. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
