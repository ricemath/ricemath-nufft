# MATLAB and Octave functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#vb)

This library adds up waves at points that are not evenly spaced, and it does this fast. You choose the accuracy, and the library can also tell you how uncertain each result is. In MATLAB and Octave you call it as `ricemath.nufft.<name>`. Every number comes from the C library through one MEX file. The MATLAB code does no math of its own. See [the function page](pages/functions.md) for plain-word explanations of the methods.

## Install

The package is not published. Build it from this repository.

### Build with Octave

Build the C library and the MEX file, then add the folders to the path:

```sh
cargo build --release -p ricemath-nufft-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_nufft_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nufft_mex.mex
```

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make an Octave package, call `build_pkg` and then `pkg install`. The function `build_pkg` writes the file `ricemath-nufft-<version>.tar.gz` in the folder that you give. It does not write in the source tree.

```matlab
addpath('matlab/pkg');
tarball = build_pkg(tempname(), which('ricemath_nufft_mex'));
pkg('install', '-local', tarball);
pkg('load', 'ricemath-nufft');
```

### Build with MATLAB

Use the `mex` command with the same files. The gate does not run this step, because the gate host has no MATLAB licence. Running `checkcode` is a step for the owner.

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_nufft_capi.a -output ricemath_nufft_mex
```

## Quick start

The script below is the file `matlab/examples/example.m`. It makes five calls and one error. The output after the marker is kept equal to the real output by the test `matlab/tests/test_docs.m`.

```matlab
% EXAMPLE Typical calls of ricemath.nufft and one error in the two output form.
%
%   Run the script after addpath of matlab/src, matlab/generated and the MEX file.
%
%   Copyright (c) 2026 Kevin J. Rice

pts = [0.0; 0.5];
vals = [1; 1];
d = ricemath.nufft.nudft1_direct(pts, vals, 1, 3);
fprintf('nudft1_direct: %.12g %.12g %.12g\n', real(d));
f = ricemath.nufft.nufft1(pts, vals, 1, 1e-9, 4);
fprintf('nufft1: count %d, first %.6f\n', numel(f), abs(f(1)));
m = ricemath.nufft.nufft2(pts, [1; 2; 3], 1, 1e-9);
fprintf('nufft2: count %d, real of first %.6f\n', numel(m), real(m(1)));
n = ricemath.nufft.scratch_len(8, 1e-6);
fprintf('scratch_len: positive %d\n', n > 0);
p = ricemath.nufft.polar(3 + 4i, struct('re', 0.01, 'im', 0.01, 'covariance', 0));
fprintf('polar: amplitude %.12g\n', p.amplitude);
[r, err] = ricemath.nufft.nufft1([0.5; 1.0], [1; 2], 1, -1, 4);
fprintf('error: empty %d, kind %s, status %d\n', isempty(r), err.kind_name, err.status);
```

<!-- expected output of matlab/examples/example.m -->
```text
nudft1_direct: 1.87758256189 2 1.87758256189
nufft1: count 4, first 1.755165
nufft2: count 2, real of first 6.000000
scratch_len: positive 1
polar: amplitude 5
error: empty 1, kind invalid_input, status 1
```

## Functions

Each function is in the package `ricemath.nufft`. Each function has two forms. In the one-output form a C error becomes a MATLAB error. In the two-output form (three outputs for a function with two results) there is no error: the result is `[]` and the last output is a struct.

| Function | In plain words |
|---|---|
| [`grid_scratch_len_2d`](#grid_scratch_len_2d) | Tells you how much working memory (in complex items) a 2-dimensional transform needs. |
| [`grid_scratch_len_3d`](#grid_scratch_len_3d) | Tells you how much working memory (in complex items) a 3-dimensional transform needs. |
| [`nudft1_direct`](#nudft1_direct) | Finds the exact (slow) sum of waves at scattered points, for evenly spaced modes. |
| [`nudft1_direct_u`](#nudft1_direct_u) | Finds the exact (slow) sum of waves at scattered points, for evenly spaced modes. |
| [`nudft2_direct`](#nudft2_direct) | Finds the exact (slow) wave sum at scattered points from evenly spaced modes. |
| [`nufft1`](#nufft1) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension. |
| [`nufft1_2d`](#nufft1_2d) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 2 dimensions. |
| [`nufft1_2d_u`](#nufft1_2d_u) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 2 dimensions. |
| [`nufft1_3d`](#nufft1_3d) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 3 dimensions. |
| [`nufft1_3d_u`](#nufft1_3d_u) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 3 dimensions. |
| [`nufft1_batch`](#nufft1_batch) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension. |
| [`nufft1_batch_u`](#nufft1_batch_u) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension. |
| [`nufft1_u`](#nufft1_u) | Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension. |
| [`nufft2`](#nufft2) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension. |
| [`nufft2_2d`](#nufft2_2d) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 2 dimensions. |
| [`nufft2_2d_u`](#nufft2_2d_u) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 2 dimensions. |
| [`nufft2_3d`](#nufft2_3d) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 3 dimensions. |
| [`nufft2_3d_u`](#nufft2_3d_u) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 3 dimensions. |
| [`nufft2_batch`](#nufft2_batch) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension. |
| [`nufft2_batch_u`](#nufft2_batch_u) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension. |
| [`nufft2_u`](#nufft2_u) | Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension. |
| [`nufft3_1d`](#nufft3_1d) | Type 3: goes from scattered points to scattered frequencies that you choose, in 1 dimension. |
| [`nufft3_1d_u`](#nufft3_1d_u) | Type 3: goes from scattered points to scattered frequencies that you choose, in 1 dimension. |
| [`nufft3_2d`](#nufft3_2d) | Type 3: goes from scattered points to scattered frequencies that you choose, in 2 dimensions. |
| [`nufft3_2d_u`](#nufft3_2d_u) | Type 3: goes from scattered points to scattered frequencies that you choose, in 2 dimensions. |
| [`nufft3_3d`](#nufft3_3d) | Type 3: goes from scattered points to scattered frequencies that you choose, in 3 dimensions. |
| [`nufft3_3d_u`](#nufft3_3d_u) | Type 3: goes from scattered points to scattered frequencies that you choose, in 3 dimensions. |
| [`nufft3_scratch_len_1d`](#nufft3_scratch_len_1d) | Tells you how much working memory (in complex items) a 1-dimensional type 3 transform needs. |
| [`nufft3_scratch_len_2d`](#nufft3_scratch_len_2d) | Tells you how much working memory (in complex items) a 2-dimensional type 3 transform needs. |
| [`nufft3_scratch_len_3d`](#nufft3_scratch_len_3d) | Tells you how much working memory (in complex items) a 3-dimensional type 3 transform needs. |
| [`polar`](#polar) | Turns a complex value and its variance into an amplitude and a phase, each with its uncertainty. |
| [`scratch_len`](#scratch_len) | Tells you how much working memory (in complex items) a one-dimensional transform needs. |

### `grid_scratch_len_2d`

**In plain words:** Tells you how much working memory (in complex items) a 2-dimensional transform needs.

**Call:** `len = ricemath.nufft.grid_scratch_len_2d(shape, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `len`: scratch length in complex items.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
shape = [2 2];
len = ricemath.nufft.grid_scratch_len_2d(shape, 1e-6);
disp(len)
```

```text
1056
```

**Method:** The library finds the size of the working memory from the grid size and `eps`.

### `grid_scratch_len_3d`

**In plain words:** Tells you how much working memory (in complex items) a 3-dimensional transform needs.

**Call:** `len = ricemath.nufft.grid_scratch_len_3d(shape, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `len`: scratch length in complex items.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
shape = [2 2 2];
len = ricemath.nufft.grid_scratch_len_3d(shape, 1e-6);
disp(len)
```

```text
32800
```

**Method:** The library finds the size of the working memory from the grid size and `eps`.

### `nudft1_direct`

**In plain words:** Finds the exact (slow) sum of waves at scattered points, for evenly spaced modes. Use it to check a fast result.

**Call:** `out = ricemath.nufft.nudft1_direct(points, strengths, sign_flag, n_modes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `n_modes` | number | none | number of output modes, real scalar | 1 or more |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(2, 1);
out = ricemath.nufft.nudft1_direct(points, strengths, 1, 3);
disp(mat2str(out, 6));
```

```text
[1.87758-0.479426i;2+0i;1.87758+0.479426i]
```

**Method:** The library adds every term of the sum. The work grows with points times modes.

### `nudft1_direct_u`

**In plain words:** Finds the exact (slow) sum of waves at scattered points, for evenly spaced modes. Use it to check a fast result. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nudft1_direct_u(points, strengths, std_strengths, std_points, sign_flag, n_modes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `n_modes` | number | none | number of output modes, real scalar | 1 or more |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(2, 1);
std_strengths = 0.1;
std_points = 0.01*ones(1,1);
[out, var] = ricemath.nufft.nudft1_direct_u(points, strengths, std_strengths, std_points, 1, 3);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[1.87758-0.479426i;2+0i;1.87758+0.479426i]
[0.0177245 0.0024755 -0.00416528;0.02 0 0;0.0177245 0.0024755 0.00416528]
```

**Method:** The library adds every term of the sum. The work grows with points times modes.

### `nudft2_direct`

**In plain words:** Finds the exact (slow) wave sum at scattered points from evenly spaced modes.

**Call:** `out = ricemath.nufft.nudft2_direct(points, modes, sign_flag)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
modes = [1; 2; 3];
out = ricemath.nufft.nudft2_direct(points, modes, 1);
disp(mat2str(out, 6));
```

```text
[6+0i;5.51033+0.958851i]
```

**Method:** The library adds every term of the sum. The work grows with points times modes.

### `nufft1`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension.

**Call:** `out = ricemath.nufft.nufft1(points, strengths, sign_flag, eps, n_modes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |
| `n_modes` | number | none | number of output modes, real scalar | 1 or more |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(2, 1);
out = ricemath.nufft.nufft1(points, strengths, 1, 1e-6, 4);
disp(mat2str(out, 6));
```

```text
[1.5403-0.841471i;1.87758-0.479426i;2+0i;1.87758+0.479426i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft1_2d`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 2 dimensions.

**Call:** `out = ricemath.nufft.nufft1_2d(points, strengths, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0; 0.5 0.5];
strengths = ones(2, 1);
shape = [2 2];
out = ricemath.nufft.nufft1_2d(points, strengths, shape, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[1.5403-0.841471i;1.87758-0.479426i;1.87758-0.479426i;2+0i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft1_2d_u`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 2 dimensions. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft1_2d_u(points, strengths, std_strengths, std_points, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0; 0.5 0.5];
strengths = ones(2, 1);
std_strengths = 0.1;
std_points = 0.01*ones(1,2);
shape = [2 2];
[out, var] = ricemath.nufft.nufft1_2d_u(points, strengths, std_strengths, std_points, shape, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[1.5403-0.841471i;1.87758-0.479426i;1.87758-0.479426i;2+0i]
[0.0130609 0.00733912 -0.00445556;0.0177245 0.0024755 -0.00416528;0.0177245 0.0024755 -0.00416528;0.02 1.24917e-14 0]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft1_3d`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 3 dimensions.

**Call:** `out = ricemath.nufft.nufft1_3d(points, strengths, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0 0; 0.5 0.5 0.5];
strengths = ones(2, 1);
shape = [2 2 2];
out = ricemath.nufft.nufft1_3d(points, strengths, shape, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[1.07074-0.997495i;1.5403-0.841471i;1.5403-0.841471i;1.87758-0.479426i;1.5403-0.841471i;1.87758-0.479426i;1.87758-0.479426i;2+0i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft1_3d_u`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 3 dimensions. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft1_3d_u(points, strengths, std_strengths, std_points, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0 0; 0.5 0.5 0.5];
strengths = ones(2, 1);
std_strengths = 0.1;
std_points = 0.01*ones(1,3);
shape = [2 2 2];
[out, var] = ricemath.nufft.nufft1_3d_u(points, strengths, std_strengths, std_points, shape, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[1.07074-0.997495i;1.5403-0.841471i;1.5403-0.841471i;1.87758-0.479426i;1.5403-0.841471i;1.87758-0.479426i;1.87758-0.479426i;2+0i]
[0.0103485 0.0102515 -0.000684432;0.0130609 0.00733912 -0.00445556;0.0130609 0.00733912 -0.00445556;0.0177245 0.0024755 -0.00416528;0.0130609 0.00733912 -0.00445556;0.0177245 0.0024755 -0.00416528;0.0177245 0.0024755 -0.00416528;0.02 1.8735e-14 0]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft1_batch`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension. It handles many data vectors for the same points in one call.

**Call:** `out = ricemath.nufft.nufft1_batch(points, strengths, count, sign_flag, eps, mode_order, n_modes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `count` | number array | none | number of vectors, real scalar (1 or more) | 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |
| `mode_order` | number | none | 0 for rising order, 1 for FFT order | 0 or 1 |
| `n_modes` | number | none | number of output modes, real scalar | 1 or more |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(4, 1);
out = ricemath.nufft.nufft1_batch(points, strengths, 2, 1, 1e-6, 0, 4);
disp(mat2str(out, 6));
```

```text
[1.5403-0.841471i;1.87758-0.479426i;2+0i;1.87758+0.479426i;1.5403-0.841471i;1.87758-0.479426i;2+0i;1.87758+0.479426i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft1_batch_u`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension. It handles many data vectors for the same points in one call. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft1_batch_u(points, strengths, std_strengths, std_points, count, sign_flag, eps, mode_order, n_modes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `count` | number array | none | number of vectors, real scalar (1 or more) | 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |
| `mode_order` | number | none | 0 for rising order, 1 for FFT order | 0 or 1 |
| `n_modes` | number | none | number of output modes, real scalar | 1 or more |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(4, 1);
std_strengths = 0.1;
std_points = zeros(1,1);
[out, var] = ricemath.nufft.nufft1_batch_u(points, strengths, std_strengths, std_points, 2, 1, 1e-6, 0, 4);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[1.5403-0.841471i;1.87758-0.479426i;2+0i;1.87758+0.479426i;1.5403-0.841471i;1.87758-0.479426i;2+0i;1.87758+0.479426i]
[0.0129193 0.00708073 -0.00454649;0.0177015 0.00229849 -0.00420735;0.02 6.24327e-15 0;0.0177015 0.00229849 0.00420735]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft1_u`

**In plain words:** Type 1: goes from values at scattered points to evenly spaced Fourier modes, in 1 dimension. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft1_u(points, strengths, std_strengths, std_points, sign_flag, eps, n_modes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |
| `n_modes` | number | none | number of output modes, real scalar | 1 or more |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(2, 1);
std_strengths = 0.1;
std_points = 0.01*ones(1,1);
[out, var] = ricemath.nufft.nufft1_u(points, strengths, std_strengths, std_points, 1, 1e-6, 4);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[1.5403-0.841471i;1.87758-0.479426i;2+0i;1.87758+0.479426i]
[0.0132025 0.0075975 -0.00436463;0.0177245 0.0024755 -0.00416528;0.02 6.24327e-15 0;0.0177245 0.0024755 0.00416528]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft2`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension.

**Call:** `out = ricemath.nufft.nufft2(points, modes, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
modes = [1; 2; 3];
out = ricemath.nufft.nufft2(points, modes, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[6-5.00899e-16i;5.51033+0.958851i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft2_2d`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 2 dimensions.

**Call:** `out = ricemath.nufft.nufft2_2d(points, modes, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0; 0.5 0.5];
modes = (1:4)';
shape = [2 2];
out = ricemath.nufft.nufft2_2d(points, modes, shape, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[10-1.09866e-15i;8.92822-3.2386i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft2_2d_u`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 2 dimensions. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft2_2d_u(points, modes, std_strengths, std_points, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0; 0.5 0.5];
modes = (1:4)';
std_strengths = 0.1;
std_points = 0.01*ones(1,2);
shape = [2 2];
[out, var] = ricemath.nufft.nufft2_2d_u(points, modes, std_strengths, std_points, shape, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[10-1.09866e-15i;8.92822-3.2386i]
[0.04 0.0025 -3.76564e-18;0.0291661 0.0132115 -0.0118246]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft2_3d`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 3 dimensions.

**Call:** `out = ricemath.nufft.nufft2_3d(points, modes, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0 0; 0.5 0.5 0.5];
modes = (1:8)';
shape = [2 2 2];
out = ricemath.nufft.nufft2_3d(points, modes, shape, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[36-6.02575e-15i;28.3927-17.5624i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft2_3d_u`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 3 dimensions. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft2_3d_u(points, modes, std_strengths, std_points, shape, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `shape` | number array | none | vector of D positive integers (grid size) | each item 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0 0; 0.5 0.5 0.5];
modes = (1:8)';
std_strengths = 0.1;
std_points = 0.01*ones(1,3);
shape = [2 2 2];
[out, var] = ricemath.nufft.nufft2_3d_u(points, modes, std_strengths, std_points, shape, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[36-6.02575e-15i;28.3927-17.5624i]
[0.08 0.0552 3.85574e-18;0.0688079 0.0614504 -0.00190919]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft2_batch`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension. It handles many data vectors for the same points in one call.

**Call:** `out = ricemath.nufft.nufft2_batch(points, modes, count, sign_flag, eps, mode_order)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `count` | number array | none | number of vectors, real scalar (1 or more) | 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |
| `mode_order` | number | none | 0 for rising order, 1 for FFT order | 0 or 1 |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
modes = (1:6)';
out = ricemath.nufft.nufft2_batch(points, modes, 2, 1, 1e-6, 0);
disp(mat2str(out, 6));
```

```text
[6-5.00899e-16i;5.51033+0.958851i;15-1.31622e-15i;13.7758+0.958851i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft2_batch_u`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension. It handles many data vectors for the same points in one call. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft2_batch_u(points, modes, std_strengths, std_points, count, sign_flag, eps, mode_order)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `count` | number array | none | number of vectors, real scalar (1 or more) | 1 or more |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |
| `mode_order` | number | none | 0 for rising order, 1 for FFT order | 0 or 1 |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
modes = (1:6)';
std_strengths = 0.1;
std_points = zeros(1,1);
[out, var] = ricemath.nufft.nufft2_batch_u(points, modes, std_strengths, std_points, 2, 1, 1e-6, 0);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[6-5.00899e-16i;5.51033+0.958851i;15-1.31622e-15i;13.7758+0.958851i]
[0.03 1.88322e-14 -1.31932e-18;0.025403 0.00459698 -7.26879e-19]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft2_u`

**In plain words:** Type 2: goes from evenly spaced Fourier modes to values at scattered points, in 1 dimension. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft2_u(points, modes, std_strengths, std_points, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `modes` | complex vector | none | complex vector of mode values | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
modes = [1; 2; 3];
std_strengths = 0.1;
std_points = 0.01*ones(1,1);
[out, var] = ricemath.nufft.nufft2_u(points, modes, std_strengths, std_points, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[6-5.00899e-16i;5.51033+0.958851i]
[0.03 0.0004 -1.30497e-18;0.0257708 0.00490504 -0.000336588]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft3_1d`

**In plain words:** Type 3: goes from scattered points to scattered frequencies that you choose, in 1 dimension.

**Call:** `out = ricemath.nufft.nufft3_1d(points, strengths, targets, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(2, 1);
targets = [0; 1];
out = ricemath.nufft.nufft3_1d(points, strengths, targets, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[2+0i;1.87758+0.479426i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft3_1d_u`

**In plain words:** Type 3: goes from scattered points to scattered frequencies that you choose, in 1 dimension. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft3_1d_u(points, strengths, std_strengths, std_points, targets, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
strengths = ones(2, 1);
std_strengths = 0.1;
std_points = 0.01*ones(1,1);
targets = [0; 1];
[out, var] = ricemath.nufft.nufft3_1d_u(points, strengths, std_strengths, std_points, targets, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[2+0i;1.87758+0.479426i]
[0.02 0 0;0.0177245 0.0024755 0.00416528]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft3_2d`

**In plain words:** Type 3: goes from scattered points to scattered frequencies that you choose, in 2 dimensions.

**Call:** `out = ricemath.nufft.nufft3_2d(points, strengths, targets, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0; 0.5 0.5];
strengths = ones(2, 1);
targets = [0 0; 1 1];
out = ricemath.nufft.nufft3_2d(points, strengths, targets, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[2+0i;1.5403+0.841471i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft3_2d_u`

**In plain words:** Type 3: goes from scattered points to scattered frequencies that you choose, in 2 dimensions. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft3_2d_u(points, strengths, std_strengths, std_points, targets, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0; 0.5 0.5];
strengths = ones(2, 1);
std_strengths = 0.1;
std_points = 0.01*ones(1,2);
targets = [0 0; 1 1];
[out, var] = ricemath.nufft.nufft3_2d_u(points, strengths, std_strengths, std_points, targets, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[2+0i;1.5403+0.841471i]
[0.02 0 0;0.0130609 0.00733912 0.00445556]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft3_3d`

**In plain words:** Type 3: goes from scattered points to scattered frequencies that you choose, in 3 dimensions.

**Call:** `out = ricemath.nufft.nufft3_3d(points, strengths, targets, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order).
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0 0; 0.5 0.5 0.5];
strengths = ones(2, 1);
targets = [0 0 0; 1 1 1];
out = ricemath.nufft.nufft3_3d(points, strengths, targets, 1, 1e-6);
disp(mat2str(out, 6));
```

```text
[2+0i;1.07074+0.997495i]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel.

### `nufft3_3d_u`

**In plain words:** Type 3: goes from scattered points to scattered frequencies that you choose, in 3 dimensions. It also carries the uncertainty of the inputs and gives the variance of each result.

**Call:** `[out, variance] = ricemath.nufft.nufft3_3d_u(points, strengths, std_strengths, std_points, targets, sign_flag, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `strengths` | complex vector | none | complex vector, one value for each point | none |
| `std_strengths` | complex vector | unit of the input | complex vector, one item or one for each sample | none |
| `std_points` | number array | unit of the input | real array, one row or one row for each point, in radians | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `sign_flag` | number | none | 0 for the minus sign, 1 for the plus sign | 0 or 1 |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `out`: complex column vector (grid results in C order); `variance`: struct with re, im and covariance columns.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0 0; 0.5 0.5 0.5];
strengths = ones(2, 1);
std_strengths = 0.1;
std_points = 0.01*ones(1,3);
targets = [0 0 0; 1 1 1];
[out, var] = ricemath.nufft.nufft3_3d_u(points, strengths, std_strengths, std_points, targets, 1, 1e-6);
disp(mat2str(out, 6));
disp(mat2str([var.re var.im var.covariance], 6));
```

```text
[2+0i;1.07074+0.997495i]
[0.02 0 0;0.0103485 0.0102515 0.000684432]
```

**Method:** The library spreads each point over a fine grid with a smooth kernel, runs a fast Fourier transform, and removes the blur of the kernel. It moves the variance of the inputs to the output with the first derivative rule.

### `nufft3_scratch_len_1d`

**In plain words:** Tells you how much working memory (in complex items) a 1-dimensional type 3 transform needs.

**Call:** `len = ricemath.nufft.nufft3_scratch_len_1d(points, targets, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `len`: scratch length in complex items.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0; 0.5];
targets = [0; 1];
len = ricemath.nufft.nufft3_scratch_len_1d(points, targets, 1e-6);
disp(len)
```

```text
289
```

**Method:** The library finds the size of the working memory from the grid size and `eps`.

### `nufft3_scratch_len_2d`

**In plain words:** Tells you how much working memory (in complex items) a 2-dimensional type 3 transform needs.

**Call:** `len = ricemath.nufft.nufft3_scratch_len_2d(points, targets, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `len`: scratch length in complex items.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0; 0.5 0.5];
targets = [0 0; 1 1];
len = ricemath.nufft.nufft3_scratch_len_2d(points, targets, 1e-6);
disp(len)
```

```text
17601
```

**Method:** The library finds the size of the working memory from the grid size and `eps`.

### `nufft3_scratch_len_3d`

**In plain words:** Tells you how much working memory (in complex items) a 3-dimensional type 3 transform needs.

**Call:** `len = ricemath.nufft.nufft3_scratch_len_3d(points, targets, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | number array | radian | real array, n rows of D columns, in radians | none |
| `targets` | number array | none | real array, n rows of D columns | none |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `len`: scratch length in complex items.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
points = [0 0 0; 0.5 0.5 0.5];
targets = [0 0 0; 1 1 1];
len = ricemath.nufft.nufft3_scratch_len_3d(points, targets, 1e-6);
disp(len)
```

```text
2133217
```

**Method:** The library finds the size of the working memory from the grid size and `eps`.

### `polar`

**In plain words:** Turns a complex value and its variance into an amplitude and a phase, each with its uncertainty.

**Call:** `[out, variance] = ricemath.nufft.polar(value, variance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | complex | none | complex array | none |
| `variance` | number | none | struct with the real fields re, im and covariance | none |

**Result:** `out`: struct with amplitude, amplitude_std_dev, phase, phase_std_dev.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
value = 3 + 4i;
variance = struct('re', 0.01, 'im', 0.01, 'covariance', 0);
[r] = ricemath.nufft.polar(value, variance);
disp(mat2str([r.amplitude r.amplitude_std_dev r.phase r.phase_std_dev], 6))
```

```text
[5 0.1 0.927295 0.02]
```

**Method:** The library finds the amplitude and the phase of the value, and moves the variance through them with the first derivative rule.

### `scratch_len`

**In plain words:** Tells you how much working memory (in complex items) a one-dimensional transform needs.

**Call:** `len = ricemath.nufft.scratch_len(n, eps)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | none | number of modes, real scalar | none |
| `eps` | number | none | relative accuracy, real scalar | 1e-12 to 0.1 (double), 1e-5 to 0.1 (single) |

**Result:** `len`: scratch length in complex items.
A single input gives a single result. In the error form `[..., err] = ...` the last output is the error struct (see [Errors](#errors)).

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:nufft:invalid_input` | An input is out of its limits (for example `eps` too small). | Use a value inside the limits of the table. |
| `ricemath:nufft:length` | Two inputs have sizes that do not fit. | Give arrays of matching size. |
| `ricemath:nufft:overflow` | A size is too large for the library. | Use fewer points or a smaller grid. |

**Example:**

```matlab
n = 8;
len = ricemath.nufft.scratch_len(n, 1e-6);
disp(len)
```

```text
32
```

**Method:** The library finds the size of the working memory from the grid size and `eps`.

## Errors

In the one-output form the error identifier is `ricemath:nufft:<kind>`. The kind is `invalid_input`, `length`, `overflow`, `null_pointer` or `internal`.

In the two-output form `[r, err] = f(...)` never throws for a C status. Then `r` is `[]`, and `err` has these fields:

| Field | Meaning |
|---|---|
| `status` | The C status code (1 for `invalid_input`, 2 for `length`). |
| `kind_name` | The kind, as text. |
| `message` | The C error text. |
| `name`, `reason` | The name of the bad input and the reason. |
| `expected`, `found` | Only for a `length` error: the two sizes. |

On success `err` is `[]`.

## Number types

All inputs go to the C library as double. If one numeric input is of class `single`, the call uses the single-precision export and the results are `single`. Complex inputs are complex doubles or singles.

## Accuracy

The value `eps` is the relative accuracy. It must lie in 1e-12 to 0.1 for double and 1e-5 to 0.1 for single. A smaller `eps` costs more time. The direct functions (`nudft1_direct`, `nudft2_direct`) are exact sums that you can use to check a fast result.

## Bits

The results have the same bits as the Rust core. The test `matlab/tests/test_replay.m` replays every fixture row and compares the bits, the status codes and the detail fields. The test `matlab/tests/test_part1.m` compares bits of results from one Rust run.

## Release notes

The package is not published. There is no File Exchange upload. The version is the version in `Cargo.toml`.

## Help

Type `help ricemath.nufft.nufft1` for the text of one function. See `docs/c-api.md` for the C library.

## Technical notes

- Lint: `mh_style`, `mh_lint` and `mh_metric --ci` run over `matlab/`. A lint exception is written as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. The gate also compiles `matlab/src/mex_core.c` with strict C warnings and runs the C lint.
- Generated code: `python3 tools/matlab/gen_mex.py --check` fails when `matlab/generated/` is not the output of the generator. Do not edit that folder by hand.
- Tests: `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` file with `%!test` blocks. The test `test_docs.m` checks this document. The test `test_pkg.m` builds the package and installs it in a temporary folder.
- Functions that have no C export are not bound.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
