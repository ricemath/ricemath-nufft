# Excel XLL

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#vb)

The Excel XLL is a Windows add-in file. It gives 20 worksheet functions with the names `NUFFT.<ID>`. The functions compute the non-uniform Fourier transform (NUFFT) and the direct sum (NUDFT) of the C library. They also give standard uncertainties. The XLL runs in 64-bit Excel for Windows. It is not signed and it is not published.

## Install

These steps are for the owner of the computer. The XLL is never signed (owner decision D55). Excel and Windows can warn about an unsigned add-in. The build has no signing step and no certificate placeholder.

1. Build the file (see `## Technical notes`). The output is `target/xll/ricemath_nufft.xll`.
2. Copy the file to a trusted folder, for example a folder that only you can write to.
3. Right-click the file. Choose **Properties**. When you see **Unblock** at the bottom, tick it and choose **OK**. A file that comes from a download has this mark.
4. In Excel choose **File > Options > Add-ins**. In the box **Manage** choose **Excel Add-ins**. Choose **Go**, then **Browse**, and pick the file.
5. Windows SmartScreen or Excel can show a warning for an unsigned add-in. Read the warning. Continue only when you trust the file.

Load only one route. The Office.js add-in (see `docs/excel.md`) gives the same names `NUFFT.<ID>`. It runs in Excel for the web, Mac and Windows. The XLL runs in Windows desktop Excel only. It needs no web server and it is faster on large sheets. Do not load both at the same time.

## Quick start

Type this in a cell. The cell shows four numbers: amplitude, its standard deviation, phase (rad) and its standard deviation (rad).

```text
=NUFFT.POLAR({3,4}, {0.01,0.02,0.003})
```

An error is a cell error. A negative variance gives `#NUM!`:

```text
=NUFFT.POLAR({3,4}, {-1,0.02,0.003})
```

## Functions

Each function returns an array. Fill it as an array formula, or use dynamic arrays. The index lists every function with its C function.

| Excel name | Shape | C function |
|---|---|---|
| `NUFFT.POLAR` | uncertainty | `rm_nufft_polar` |
| `NUFFT.NUDFT1_DIRECT` | nudft | `rm_nufft_nudft1_direct` |
| `NUFFT.NUDFT1_DIRECT_U` | nudft_u | `rm_nufft_nudft1_direct_u` |
| `NUFFT.NUFFT1` | line | `rm_nufft_nufft1` |
| `NUFFT.NUFFT2` | line | `rm_nufft_nufft2` |
| `NUFFT.NUDFT2_DIRECT` | nudft | `rm_nufft_nudft2_direct` |
| `NUFFT.NUFFT1_U` | line_u | `rm_nufft_nufft1_u` |
| `NUFFT.NUFFT2_U` | line_u | `rm_nufft_nufft2_u` |
| `NUFFT.NUFFT1_2D` | grid2 | `rm_nufft_nufft1_2d` |
| `NUFFT.NUFFT1_2D_U` | grid2_u | `rm_nufft_nufft1_2d_u` |
| `NUFFT.NUFFT2_2D` | grid2 | `rm_nufft_nufft2_2d` |
| `NUFFT.NUFFT2_2D_U` | grid2_u | `rm_nufft_nufft2_2d_u` |
| `NUFFT.NUFFT1_3D` | grid3 | `rm_nufft_nufft1_3d` |
| `NUFFT.NUFFT1_3D_U` | grid3_u | `rm_nufft_nufft1_3d_u` |
| `NUFFT.NUFFT2_3D` | grid3 | `rm_nufft_nufft2_3d` |
| `NUFFT.NUFFT2_3D_U` | grid3_u | `rm_nufft_nufft2_3d_u` |
| `NUFFT.NUFFT1_BATCH` | batch | `rm_nufft_nufft1_batch` |
| `NUFFT.NUFFT1_BATCH_U` | batch_u | `rm_nufft_nufft1_batch_u` |
| `NUFFT.NUFFT2_BATCH` | batch | `rm_nufft_nufft2_batch` |
| `NUFFT.NUFFT2_BATCH_U` | batch_u | `rm_nufft_nufft2_batch_u` |
| `NUFFT.SCRATCH_LEN` | len | `rm_nufft_scratch_len` |
| `NUFFT.GRID_SCRATCH_LEN_2D` | grid_len2 | `rm_nufft_grid_scratch_len_2d` |
| `NUFFT.GRID_SCRATCH_LEN_3D` | grid_len3 | `rm_nufft_grid_scratch_len_3d` |
| `NUFFT.NUFFT3_SCRATCH_LEN_1D` | len3_1 | `rm_nufft_nufft3_scratch_len_1d` |
| `NUFFT.NUFFT3_1D` | t3_1 | `rm_nufft_nufft3_1d` |
| `NUFFT.NUFFT3_1D_U` | t3_1_u | `rm_nufft_nufft3_1d_u` |
| `NUFFT.NUFFT3_SCRATCH_LEN_2D` | len3_2 | `rm_nufft_nufft3_scratch_len_2d` |
| `NUFFT.NUFFT3_2D` | t3_2 | `rm_nufft_nufft3_2d` |
| `NUFFT.NUFFT3_2D_U` | t3_2_u | `rm_nufft_nufft3_2d_u` |
| `NUFFT.NUFFT3_SCRATCH_LEN_3D` | len3_3 | `rm_nufft_nufft3_scratch_len_3d` |
| `NUFFT.NUFFT3_3D` | t3_3 | `rm_nufft_nufft3_3d` |
| `NUFFT.NUFFT3_3D_U` | t3_3_u | `rm_nufft_nufft3_3d_u` |

Enum numbers: `sign` is -1 or 1 (the sign of the exponent). The batch `setup` cell holds `count, sign, eps, order`. `order` 0 gives the modes in rising order. `order` 1 gives the modes in FFT order.

### `NUFFT.POLAR`

**In plain words:** Amplitude and phase of a complex value, with standard uncertainties.

**Call:** `=NUFFT.POLAR(value, variance)`. C function: `rm_nufft_polar`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | range or value | unit of data | real, imaginary part | numbers |
| `variance` | range or value | rows | var real, var imaginary, covariance | whole number |

**Result:** amplitude, its std dev, phase (rad), its std dev (rad). The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** `=NUFFT.POLAR({3,4}, {0.01,0.02,0.003})` gives `5, 0.138852439662, 0.927295218002, 0.0207074865689`.

**Method:** the XLL reads the cells, calls `rm_nufft_polar` and writes the result back. It does no own mathematics.

### `NUFFT.NUDFT1_DIRECT`

**In plain words:** Direct non-uniform sum, one row per mode.

**Call:** `=NUFFT.NUDFT1_DIRECT(points, strengths, sign, out)`. C function: `rm_nufft_nudft1_direct`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | positions in rad, one column | finite numbers |
| `strengths` | range or value | unit of data | one row per point (real, imaginary) | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `out` | number | count | number of modes | whole number above 0 |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** with the points and strengths of the section `## Example`, `=NUFFT.NUDFT1_DIRECT(points, strengths, 1, 2)` gives the two rows `3.42557415098, 1.92777040424` and `1.5, 1`.

**Method:** the XLL reads the cells, calls `rm_nufft_nudft1_direct` and writes the result back. It does no own mathematics.

### `NUFFT.NUDFT1_DIRECT_U`

**In plain words:** Direct non-uniform sum with variance.

**Call:** `=NUFFT.NUDFT1_DIRECT_U(points, strengths, std_dev, sign, out)`. C function: `rm_nufft_nudft1_direct_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `strengths` | range or value | unit of data | (real, imaginary) rows | numbers |
| `std_dev` | range or value | unit of strengths | one cell, or real and imaginary, in the unit of the strengths | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `out` | number | count | modes | whole number above 0 |

**Result:** re, im, var re, var im, covariance. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nudft1_direct_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1`

**In plain words:** Fast non-uniform transform, one row per mode.

**Call:** `=NUFFT.NUFFT1(points, strengths, sign, eps, out, scratch)`. C function: `rm_nufft_nufft1`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `strengths` | range or value | unit of data | (real, imaginary) rows | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | relative tolerance above 0 | above 0 |
| `out` | number | count | number of modes | whole number above 0 |
| `scratch` | number | complex values | working length in complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** with the points and strengths of the section `## Example`, `=NUFFT.NUFFT1(points, strengths, 1, 1E-6, 4, scratch)` gives four rows. The first row is `3.91763751168, 2.65352518126`.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2`

**In plain words:** Fast transform from modes to points, one row per point.

**Call:** `=NUFFT.NUFFT2(points, modes, sign, eps, out, scratch)`. C function: `rm_nufft_nufft2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | tolerance above 0 | above 0 |
| `out` | number | count | number of points | whole number above 0 |
| `scratch` | number | complex values | working length in complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2` and writes the result back. It does no own mathematics.

### `NUFFT.NUDFT2_DIRECT`

**In plain words:** Direct sum from modes to points, one row per point.

**Call:** `=NUFFT.NUDFT2_DIRECT(points, modes, sign, out)`. C function: `rm_nufft_nudft2_direct`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `out` | number | count | number of points | whole number above 0 |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nudft2_direct` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1_U`

**In plain words:** Fast transform, variance.

**Call:** `=NUFFT.NUFFT1_U(points, strengths, std_dev, sign, eps, out, variance, scratch)`. C function: `rm_nufft_nufft1_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `strengths` | range or value | unit of data | (re, im) rows | numbers |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | tolerance above 0 | above 0 |
| `out` | number | count | number of modes | whole number above 0 |
| `variance` | number | rows | rows | whole number |
| `scratch` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2_U`

**In plain words:** Fast transform, variance.

**Call:** `=NUFFT.NUFFT2_U(points, modes, std_dev, sign, eps, out, variance, scratch)`. C function: `rm_nufft_nufft2_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | tolerance above 0 | above 0 |
| `out` | number | count | number of points | whole number above 0 |
| `variance` | number | rows | rows | whole number |
| `scratch` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1_2D`

**In plain words:** Fast 2D transform.

**Call:** `=NUFFT.NUFFT1_2D(points, strengths, shape, sign, eps, out, scratch)`. C function: `rm_nufft_nufft1_2d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 2 per point | finite numbers |
| `strengths` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 2 integers | whole numbers above 0 |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | tolerance above 0 | above 0 |
| `out` | number | count | number of grid modes | whole number above 0 |
| `scratch` | number | complex values | complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1_2d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1_2D_U`

**In plain words:** Fast 2D transform, variance.

**Call:** `=NUFFT.NUFFT1_2D_U(points, strengths, shape, std_dev, sign, eps, buffers, scratch)`. C function: `rm_nufft_nufft1_2d_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 2 per point | finite numbers |
| `strengths` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 2 integers | whole numbers above 0 |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | above 0 | above 0 |
| `buffers` | number | rows | result rows | whole number |
| `scratch` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1_2d_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2_2D`

**In plain words:** Fast 2D transform.

**Call:** `=NUFFT.NUFFT2_2D(points, modes, shape, sign, eps, out, scratch)`. C function: `rm_nufft_nufft2_2d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 2 per point | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 2 integers | whole numbers above 0 |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | tolerance above 0 | above 0 |
| `out` | number | count | number of points | whole number above 0 |
| `scratch` | number | complex values | complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2_2d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2_2D_U`

**In plain words:** Fast 2D transform, variance.

**Call:** `=NUFFT.NUFFT2_2D_U(points, modes, shape, std_dev, sign, eps, buffers, scratch)`. C function: `rm_nufft_nufft2_2d_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 2 per point | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 2 integers | whole numbers above 0 |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | above 0 | above 0 |
| `buffers` | number | rows | result rows | whole number |
| `scratch` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2_2d_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1_3D`

**In plain words:** Fast 3D transform.

**Call:** `=NUFFT.NUFFT1_3D(points, strengths, shape, sign, eps, out, scratch)`. C function: `rm_nufft_nufft1_3d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 3 per point | finite numbers |
| `strengths` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 3 integers | whole numbers above 0 |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | tolerance above 0 | above 0 |
| `out` | number | count | number of grid modes | whole number above 0 |
| `scratch` | number | complex values | complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1_3d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1_3D_U`

**In plain words:** Fast 3D transform, variance.

**Call:** `=NUFFT.NUFFT1_3D_U(points, strengths, shape, std_dev, sign, eps, buffers, scratch)`. C function: `rm_nufft_nufft1_3d_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 3 per point | finite numbers |
| `strengths` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 3 integers | whole numbers above 0 |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | above 0 | above 0 |
| `buffers` | number | rows | result rows | whole number |
| `scratch` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1_3d_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2_3D`

**In plain words:** Fast 3D transform.

**Call:** `=NUFFT.NUFFT2_3D(points, modes, shape, sign, eps, out, scratch)`. C function: `rm_nufft_nufft2_3d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 3 per point | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 3 integers | whole numbers above 0 |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | tolerance above 0 | above 0 |
| `out` | number | count | number of points | whole number above 0 |
| `scratch` | number | complex values | complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2_3d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2_3D_U`

**In plain words:** Fast 3D transform, variance.

**Call:** `=NUFFT.NUFFT2_3D_U(points, modes, shape, std_dev, sign, eps, buffers, scratch)`. C function: `rm_nufft_nufft2_3d_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad, 3 per point | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `shape` | range or value | count | 3 integers | whole numbers above 0 |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `sign` | number | 1 | -1 or 1 | -1 or 1 |
| `eps` | number | 1 | above 0 | above 0 |
| `buffers` | number | rows | result rows | whole number |
| `scratch` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2_3d_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1_BATCH`

**In plain words:** Several transforms on the same points.

**Call:** `=NUFFT.NUFFT1_BATCH(points, strengths, setup, out, memory)`. C function: `rm_nufft_nufft1_batch`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `strengths` | range or value | unit of data | (re, im) rows, one block per transform | numbers |
| `setup` | range or value | mixed | count, sign, eps, order (0 rising, 1 FFT) | count, sign, eps, order |
| `out` | number | count | rows of result | whole number above 0 |
| `memory` | number | complex values | scratch, complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1_batch` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT1_BATCH_U`

**In plain words:** Several transforms, with variance.

**Call:** `=NUFFT.NUFFT1_BATCH_U(points, strengths, std_dev, setup, out, variance, memory)`. C function: `rm_nufft_nufft1_batch_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `strengths` | range or value | unit of data | (re, im) rows | numbers |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `setup` | range or value | mixed | count, sign, eps, order (0 rising, 1 FFT) | count, sign, eps, order |
| `out` | number | count | rows | whole number above 0 |
| `variance` | number | rows | rows | whole number |
| `memory` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft1_batch_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2_BATCH`

**In plain words:** Several transforms on the same points.

**Call:** `=NUFFT.NUFFT2_BATCH(points, modes, setup, out, memory)`. C function: `rm_nufft_nufft2_batch`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows, one block per transform | numbers |
| `setup` | range or value | mixed | count, sign, eps, order (0 rising, 1 FFT) | count, sign, eps, order |
| `out` | number | count | rows of result | whole number above 0 |
| `memory` | number | complex values | scratch, complex values | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2_batch` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT2_BATCH_U`

**In plain words:** Several transforms, with variance.

**Call:** `=NUFFT.NUFFT2_BATCH_U(points, modes, std_dev, setup, out, variance, memory)`. C function: `rm_nufft_nufft2_batch_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | rad | rad | finite numbers |
| `modes` | range or value | unit of data | (re, im) rows | numbers |
| `std_dev` | range or value | unit of strengths | one cell, or re and im | numbers |
| `setup` | range or value | mixed | count, sign, eps, order (0 rising, 1 FFT) | count, sign, eps, order |
| `out` | number | count | rows | whole number above 0 |
| `variance` | number | rows | rows | whole number |
| `memory` | number | complex values | complex values | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft2_batch_u` and writes the result back. It does no own mathematics.

### `NUFFT.SCRATCH_LEN`

**In plain words:** Working length in complex values for a 1D transform.

**Call:** `=NUFFT.SCRATCH_LEN(n, eps)`. C function: `rm_nufft_scratch_len`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number |  | n of the call | whole number |
| `eps` | number |  | eps of the call | finite number above 0 |

**Result:** one number. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_scratch_len` and writes the result back. It does no own mathematics.

### `NUFFT.GRID_SCRATCH_LEN_2D`

**In plain words:** Working length in complex values for a 2D transform.

**Call:** `=NUFFT.GRID_SCRATCH_LEN_2D(shape, eps)`. C function: `rm_nufft_grid_scratch_len_2d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | range or value | mixed | shape of the call | numbers |
| `eps` | number |  | eps of the call | finite number above 0 |

**Result:** one number. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_grid_scratch_len_2d` and writes the result back. It does no own mathematics.

### `NUFFT.GRID_SCRATCH_LEN_3D`

**In plain words:** Working length in complex values for a 3D transform.

**Call:** `=NUFFT.GRID_SCRATCH_LEN_3D(shape, eps)`. C function: `rm_nufft_grid_scratch_len_3d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | range or value | mixed | shape of the call | numbers |
| `eps` | number |  | eps of the call | finite number above 0 |

**Result:** one number. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_grid_scratch_len_3d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_SCRATCH_LEN_1D`

**In plain words:** Working length in complex values for a 1D type 3 transform.

**Call:** `=NUFFT.NUFFT3_SCRATCH_LEN_1D(points, targets, eps)`. C function: `rm_nufft_nufft3_scratch_len_1d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `eps` | number |  | eps of the call | finite number above 0 |

**Result:** one number. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_scratch_len_1d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_1D`

**In plain words:** Fast 1D type 3 transform.

**Call:** `=NUFFT.NUFFT3_1D(points, strengths, targets, sign, eps, out, scratch)`. C function: `rm_nufft_nufft3_1d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `strengths` | range or value | mixed | strengths of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `sign` | number |  | sign of the call | -1 or 1 |
| `eps` | number |  | eps of the call | finite number above 0 |
| `out` | number |  | out of the call | whole number |
| `scratch` | number |  | scratch of the call | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_1d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_1D_U`

**In plain words:** Fast 1D type 3 transform, variance.

**Call:** `=NUFFT.NUFFT3_1D_U(points, strengths, targets, std_dev, sign, eps, buffers, scratch)`. C function: `rm_nufft_nufft3_1d_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `strengths` | range or value | mixed | strengths of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `std_dev` | range or value | mixed | std_dev of the call | numbers |
| `sign` | number |  | sign of the call | -1 or 1 |
| `eps` | number |  | eps of the call | finite number above 0 |
| `buffers` | number |  | buffers of the call | whole number |
| `scratch` | number |  | scratch of the call | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_1d_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_SCRATCH_LEN_2D`

**In plain words:** Working length in complex values for a 2D type 3 transform.

**Call:** `=NUFFT.NUFFT3_SCRATCH_LEN_2D(points, targets, eps)`. C function: `rm_nufft_nufft3_scratch_len_2d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `eps` | number |  | eps of the call | finite number above 0 |

**Result:** one number. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_scratch_len_2d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_2D`

**In plain words:** Fast 2D type 3 transform.

**Call:** `=NUFFT.NUFFT3_2D(points, strengths, targets, sign, eps, out, scratch)`. C function: `rm_nufft_nufft3_2d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `strengths` | range or value | mixed | strengths of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `sign` | number |  | sign of the call | -1 or 1 |
| `eps` | number |  | eps of the call | finite number above 0 |
| `out` | number |  | out of the call | whole number |
| `scratch` | number |  | scratch of the call | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_2d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_2D_U`

**In plain words:** Fast 2D type 3 transform, variance.

**Call:** `=NUFFT.NUFFT3_2D_U(points, strengths, targets, std_dev, sign, eps, buffers, scratch)`. C function: `rm_nufft_nufft3_2d_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `strengths` | range or value | mixed | strengths of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `std_dev` | range or value | mixed | std_dev of the call | numbers |
| `sign` | number |  | sign of the call | -1 or 1 |
| `eps` | number |  | eps of the call | finite number above 0 |
| `buffers` | number |  | buffers of the call | whole number |
| `scratch` | number |  | scratch of the call | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_2d_u` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_SCRATCH_LEN_3D`

**In plain words:** Working length in complex values for a 3D type 3 transform.

**Call:** `=NUFFT.NUFFT3_SCRATCH_LEN_3D(points, targets, eps)`. C function: `rm_nufft_nufft3_scratch_len_3d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `eps` | number |  | eps of the call | finite number above 0 |

**Result:** one number. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_scratch_len_3d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_3D`

**In plain words:** Fast 3D type 3 transform.

**Call:** `=NUFFT.NUFFT3_3D(points, strengths, targets, sign, eps, out, scratch)`. C function: `rm_nufft_nufft3_3d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `strengths` | range or value | mixed | strengths of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `sign` | number |  | sign of the call | -1 or 1 |
| `eps` | number |  | eps of the call | finite number above 0 |
| `out` | number |  | out of the call | whole number |
| `scratch` | number |  | scratch of the call | whole number |

**Result:** real, imaginary. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_3d` and writes the result back. It does no own mathematics.

### `NUFFT.NUFFT3_3D_U`

**In plain words:** Fast 3D type 3 transform, variance.

**Call:** `=NUFFT.NUFFT3_3D_U(points, strengths, targets, std_dev, sign, eps, buffers, scratch)`. C function: `rm_nufft_nufft3_3d_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range or value | mixed | points of the call | numbers |
| `strengths` | range or value | mixed | strengths of the call | numbers |
| `targets` | range or value | mixed | targets of the call | numbers |
| `std_dev` | range or value | mixed | std_dev of the call | numbers |
| `sign` | number |  | sign of the call | -1 or 1 |
| `eps` | number |  | eps of the call | finite number above 0 |
| `buffers` | number |  | buffers of the call | whole number |
| `scratch` | number |  | scratch of the call | whole number |

**Result:** re, im, var re, var im, cov. The result is an array of numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refuses the value, or an integer is not exact. | Give a value in the limits above. |
| `#VALUE!` | An argument is text, empty, or has the wrong shape. | Give numbers in a range of the right size. |

**Example:** use the same ranges as in the section `## Example` and the arguments in the call above.

**Method:** the XLL reads the cells, calls `rm_nufft_nufft3_3d_u` and writes the result back. It does no own mathematics.

## Errors

A function gives `#NUM!` when the C library refuses the numbers: a sign other than -1 or 1, a tolerance not above 0, a negative variance, a count that is not a whole number, or an integer above 2^53. A function gives `#VALUE!` when an argument is text or has the wrong shape. A function never gives a wrong number.

## Number types

All numbers are 64-bit floating-point numbers. Excel gives integer arguments as numbers. A whole number is exact up to 2^53. Complex values are two columns: real part, imaginary part. Angles are in radians.

## Accuracy

The XLL gives the same bits as the C function. The fast transforms keep the tolerance `eps` that you give. The direct sums are exact up to rounding. The harness compares every row of the fixture results with the C library, bit for bit.

## Release notes

The XLL is not published and has no release number. See `CHANGELOG.md` of the repository.

## Help

Open an issue in the repository. Give the formula, the Excel version and the result. See also `docs/c-api.md` and `docs/excel.md`.

## Technical notes

**Build.** `tools/gate.sh` builds the file with the Rust target `x86_64-pc-windows-gnu` and mingw-w64. The output is `target/xll/ricemath_nufft.xll`. The step needs `x86_64-w64-mingw32-gcc`, `clang-tidy`, `cppcheck` and `wine`. A missing tool fails the step and names the tool.

**The declarations.** `excel-xll/src/xll_abi.h` holds the Excel C API declarations. The text is our own, written from the public reference. No Microsoft SDK file is in the tree and none is fetched. Size checks in the build pin the layout of each structure, so a wrong declaration fails to compile.

**Lint and tests.** The C files compile with `gcc` and the flags `-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Werror` and more (see `tools/gate.sh`). `clang-tidy` and `cppcheck` check the files. A lint exception is written as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`. The harness `excel-xll/tests/harness.c` loads the XLL under wine and replays every fixture row. The wine prefix is `target/xll/wine`. The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`. A lint exception uses the syntax named above and its count is in `tools/lint/baseline.txt`.

**Example.** The harness prints three results of different modules and one `#NUM!` case with 12 significant digits. The file `excel-xll/tests/docs.c` compares them with the block below, line by line. The points are `0.1, 0.5, -0.9` rad. The strengths are `(1, 0.5)`, `(-0.25, 2)` and `(0.75, -1.5)`. Rows end with `;`.

<!-- expected output of the XLL harness example -->
```text
NUFFT.POLAR({3,4}, {0.01,0.02,0.003}) -> 5, 0.138852439662, 0.927295218002, 0.0207074865689
NUFFT.NUDFT1_DIRECT(points, strengths, 1, 2) -> 3.42557415098, 1.92777040424; 1.5, 1
NUFFT.NUFFT1(points, strengths, 1, 1E-6, 4, scratch) -> 3.91763751168, 2.65352518126; 3.42557415098, 1.92777040424; 1.5, 1; -0.941942148961, 0.712734103789
NUFFT.POLAR({3,4}, {-1,0.02,0.003}) -> #NUM!
```

## Example

The points and strengths are in the Technical notes above. The harness block shows the results.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
