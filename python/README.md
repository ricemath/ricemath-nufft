# pyrmathnufft

Fast Fourier transforms for points that are not on a regular grid.
The package also gives the variance of each result when you give the
uncertainty of the samples or of the points.

## What it computes

- `nufft1`: type 1 transform. Points and strengths in, Fourier modes out.
- `nufft2`: type 2 transform. Fourier modes in, values at points out.
- `nufft3`: type 3 transform. Points to points.
- 2D, 3D and batch forms, and a direct sum (`nudft1_direct`) as a check.

Points are in radians. Pass `std_dev` or `point_std_dev` to get
`(values, variances)` instead of values.

## Install

The package is not on PyPI yet. Until then, build it from the source. You need a copy of this repository and the Rust toolchain.

1. Build the C library:

   ```
   cargo build --release
   ```

2. Run Python with `python/` on the module path. The package finds `target/release/libricemath_nufft_capi.so` by itself, or you can set `RICEMATH_NUFFT_LIB` to the file:

   ```
   cd python
   RICEMATH_NUFFT_LIB=../target/release/libricemath_nufft_capi.so python3 -c "import pyrmathnufft"
   ```

When the package is on PyPI, this command installs it:

```
pip install pyrmathnufft
```

The wheel then holds the C library. It needs no other package.

## Example

```python
import pyrmathnufft as p

print(p.nufft1([0.0], [1.0], 3))
```

Output:

```
[(0.999999999999218+2.819617309103312e-16j), (0.9999999999977971+0j), (0.999999999999218+7.054942053739668e-17j)]
```

## Errors

A bad argument raises `NufftError`. It names the argument and the reason.

```python
p.nufft1([0.0], [1.0], -1)
```

Output:

```
NufftError: size: must not be negative
```

`NufftOverflowError` means a size is too large for the library.

## Tests

`tools/gate.sh` builds the C library and runs all tests of `python/tests/` against `target/release`. To run them by hand, from `python/`:

```
RICEMATH_NUFFT_LIB=../target/release/libricemath_nufft_capi.so python3 -I -m unittest discover -s tests -t .
```
