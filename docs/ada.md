# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#vb)

`ricemath_nufft` is an Ada 2022 library for Fourier sums over sample points that are not evenly spaced. A normal FFT needs equal steps. This library does not. You choose the error that you accept, and each result is inside that error.

The library has three kinds of sum:

- Type 1: from scattered points to evenly spaced modes (frequencies).
- Type 2: from evenly spaced modes to scattered points.
- Type 3: from scattered points to any scattered frequencies that you pick.

It works in one, two and three dimensions. Each sum also has a form that gives the uncertainty of every output from the uncertainty of every input. A plan lets you sort the points one time and use them for many vectors. See [the function page](pages/functions.md) for plain-word explanations of every function.

The library has no state and does not allocate. You give the work memory. An error is a value that the function returns. The library does not raise an exception for bad input.

## Install

The crate is not in the Alire index yet. The Ada libraries will go into one crate with the name `ricemath`. Until then, use a copy of this repository.

With Alire, make a copy of this repository. Then add the crate of `ada/alire.toml` and point Alire to the `ada` folder of the copy:

```
alr with ricemath_nufft --use=path/to/ricemath-nufft/ada
```

Or add the project file to your own project file and build with `gprbuild`:

```
with "path/to/ricemath-nufft/ada/ricemath_nufft.gpr";
```

Build and run the checked example from a clone:

```
gprbuild -P ada/examples/examples.gpr
target/ada/examples/ricemath_nufft_example_main
```

The crate needs GNAT with Ada 2022 support (GNAT 13 or newer).

## Quick start

Each function is a generic package. You instantiate the packages one time for the real type that you use. Here the type is `Long_Float`:

<!-- code of ricemath_nufft_example.adb -->
```ada
   package Ops is new Ricemath_Nufft.Float_Ops (Long_Float);
   package Ty is new Ricemath_Nufft.Types (Long_Float);
   package Nd is new Ricemath_Nufft.Nudft (Long_Float, Ops, Ty);
   package Ln is new Ricemath_Nufft.Line (Long_Float, Ops, Ty, Nd);
   package Gr is new Ricemath_Nufft.Grid (Long_Float, Ops, Ty, Nd);
   package Tg is new Ricemath_Nufft.Targets (Long_Float, Ops, Ty, Nd, Ln, Gr);
   package Pl is new Ricemath_Nufft.Plan (Long_Float, Ops, Ty, Nd, Ln);
   package Un is new Ricemath_Nufft.Uncertainty (Long_Float, Ops, Ty);
```

The example data is six points (in radians), six complex strengths and the memory for the results:

<!-- code of ricemath_nufft_example.adb -->
```ada
   Eps          : constant Long_Float := 1.0E-9;
   Points       : constant Nd.Real_Array := [0.1, 0.9, 1.7, 2.5, 3.3, 4.1];
   Strengths    : constant Nd.Complex_Array :=
     [(1.0, 0.0),
      (0.5, 0.5),
      (0.0, 1.0),
      (-0.5, 0.5),
      (-1.0, 0.0),
      (0.5, -0.5)];
   Modes        : constant Nd.Complex_Array :=
     [for I in 1 .. 8 => (Long_Float (I), 0.0)];
   Std          : constant Nd.Input_Std_Dev :=
     (Strengths_Length => 1,
      Points_Length    => 1,
      Strengths        => [(0.01, 0.01)],
      Points           => [0.001]);
   Output       : Nd.Complex_Array (1 .. 8);
   Variance     : Nd.Variance_Array (1 .. 8);
   Output_6     : Nd.Complex_Array (1 .. 6);
   Variance_6   : Nd.Variance_Array (1 .. 6);
   Scratch      : Nd.Complex_Array (1 .. 40_000);
```

Three small helper procedures print a complex number, a variance and a failed status:

<!-- code of ricemath_nufft_example.adb -->
```ada
   procedure Show (Item : Ty.Complex) is
   begin
      Put (Item.Re);
      Put (' ');
      Put (Item.Im);
      New_Line;
   end Show;

   procedure Show_Variance (Item : Ty.Complex_Variance) is
   begin
      Put (Item.Re);
      Put (' ');
      Put (Item.Im);
      Put (' ');
      Put (Item.Covariance);
      New_Line;
   end Show_Variance;

   procedure Report (Item : Status) is
   begin
      if not Item.Ok then
         Put_Line ("error: " & Message (Item.Failure));
      end if;
   end Report;
```

The first call is a success. The second call has a tolerance of 2.0, which is too large, so it returns an error and leaves `Output` unchanged:

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Ln.Nufft1 (Points, Strengths, Plus, Eps, Output, Scratch));
      Show (Output (1));
      Report (Ln.Nufft1 (Points, Strengths, Plus, 2.0, Output, Scratch));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.021256 0.857415
error: eps: must be between the precision limit and 0.1
```

The example program is `ada/examples/ricemath_nufft_example.adb`. An AUnit test keeps the code and the output in this page equal to that file. Every example below uses the data above.

## Functions

Each section has the same parts. A result of type `Status` has the field `Ok`. When `Ok` is false, the field `Failure` holds the error. The numbers of the units: angles are in radians, a tolerance has no unit, and a scratch length is a count of complex items.

### Nudft1_Direct

**In plain words:** Adds up the exact Fourier sum of type 1 term by term. It is slow for many points, but it has no approximation. Use it as a check.

**Call:** `Nd.Nudft1_Direct (Points, Strengths, Exponent, Output)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Real_Array` | radians | Sample positions | Finite; period 2 pi |
| Strengths | `Complex_Array` | of your data | One value for each point | Same length as Points; finite |
| Exponent | `Sign` | none | `Minus` or `Plus` sign of the exponent | |
| Output | `Complex_Array` | of your data | The modes, from -N/2 up | Not empty |

**Result:** `Output (i)` is the sum over the points of `Strengths (j) * e^(±i k Points (j))` with `k = i - Output'Length / 2`, counting `i` from 0. With no points the result is 0.

**Errors:** `Length` named `strengths` (length differs from Points) or `out` (Output is empty): give the right length. `Invalid_Input` named `points` or `strengths`: a value is not finite; remove it. Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Nd.Nudft1_Direct (Points, Strengths, Plus, Output));
      Show (Output (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.021256 0.857415
```

**Method:** The defining sum, one term for each pair of point and mode. The work is points times modes.

### Nudft1_Direct_U

**In plain words:** The same direct sum, and also the variance of each output from the uncertainty of your inputs.

**Call:** `Nd.Nudft1_Direct_U (Points, Strengths, Std_Dev, Exponent, Output, Variance)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points, Strengths, Exponent | as `Nudft1_Direct` | | | |
| Std_Dev | `Input_Std_Dev` | of your data; radians for points | Standard uncertainty of each strength (real and imaginary part) and each point | One value for each point, or one value for all; finite; not negative |
| Output | `Complex_Array` | of your data | The modes | Not empty |
| Variance | `Variance_Array` | square of your data | Variance of Re, of Im and their covariance | Same length as Output |

**Result:** `Output` has the same bits as `Nudft1_Direct`. Each `Variance` item holds `Re`, `Im` and `Covariance`. The errors of the inputs are independent.

**Errors:** Those of `Nudft1_Direct`. `Length` or `Invalid_Input` named `std_dev`, `point_std_dev` or `variance`: a length is wrong, or a value is negative or not finite; correct it. Outputs are unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Nd.Nudft1_Direct_U (Points, Strengths, Std, Plus, Output, Variance));
      Show_Variance (Variance (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000637 0.000635 0.000006
```

**Method:** The sum is linear in the strengths, so their part is exact. The part of the positions is the first derivative; it is good when k times the uncertainty is small against 1.

### Polar

**In plain words:** Turns a complex value and its variance into amplitude and phase, each with its standard uncertainty.

**Call:** `Un.Polar (Value, Variance)` returns a `Polar_Result`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Value | `Ty.Complex` | of your data | The complex value | Finite; not zero within its uncertainty |
| Variance | `Ty.Complex_Variance` | square of your data | Variance of Re, of Im and their covariance | Finite; variances not negative |

**Result:** `Value.Amplitude`, `Value.Amplitude_Std_Dev`, `Value.Phase` (radians, from -pi to pi) and `Value.Phase_Std_Dev`.

**Errors:** `Invalid_Input` named `value`: the value is not finite, or it is zero within its uncertainty (the phase has no meaning). `Invalid_Input` named `variance`: a variance is negative or not finite. Check `Ok` before you read `Value`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      declare
         Result : constant Un.Polar_Result :=
           Un.Polar ((3.0, 4.0), (0.01, 0.04, 0.0));
      begin
         if Result.Ok then
            Put (Result.Value.Amplitude);
            Put (' ');
            Put (Result.Value.Phase);
            New_Line;
         end if;
      end;
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
5.000000 0.927295
```

**Method:** Amplitude is the hypotenuse and phase is atan2. The uncertainties use the first derivative: the variance along the value and across it, then the root of the across variance divided by the amplitude.

### Message

**In plain words:** Gives the text of an error, the same text as the Rust crate.

**Call:** `Message (Item)` returns a `String`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Item | `Error` | none | An error value, for example `Item.Failure` of a status | None |

**Result:** A text such as `out: length 6, expected 8`, or `eps: must be between the precision limit and 0.1`.

**Errors:** None. The function does not fail. A name or reason longer than 128 characters is cut.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Put_Line (Message (Length_Error ("out", 8, 6)));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
out: length 6, expected 8
```

**Method:** A text for each kind of error: invalid input, length, overflow and write.

### Nufft_Scratch_Len

**In plain words:** Tells how many complex work cells the one-dimensional functions need.

**Call:** `Ln.Nufft_Scratch_Len (N, Eps)` returns a `Length_Result`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| N | `Natural` | count | Number of modes | At least 1 |
| Eps | `Long_Float` or `Float` | none | Relative tolerance | 1e-12 to 0.1 for `Long_Float`; 1e-5 to 0.1 for `Float` |

**Result:** `Value` is the count of complex cells: twice the next power of two of the larger of N and the kernel width. `Nufft1_U` and `Nufft2_U` need the length for 2 N + 1 modes. More scratch is accepted.

**Errors:** `Invalid_Input` named `eps`: the tolerance is out of range or not finite; choose a value in range. `Invalid_Input` named `modes`: N is 0. `Overflow` named `nufft_scratch_len`: the grid does not fit in 32 bits; use fewer modes.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Put_Line (Natural'Image (Ln.Nufft_Scratch_Len (8, Eps).Value));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
 32
```

**Method:** The grid has twice the next power of two cells for the larger of the mode count and the kernel width.

### Nufft1

**In plain words:** Fast sum of type 1: from scattered points to evenly spaced modes, to the tolerance that you choose.

**Call:** `Ln.Nufft1 (Points, Strengths, Exponent, Eps, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Real_Array` | radians | Sample positions | Finite |
| Strengths | `Complex_Array` | of your data | One value for each point | Same length as Points; finite |
| Exponent | `Sign` | none | Sign of the exponent | `Minus` or `Plus` |
| Eps | `Long_Float` or `Float` | none | Relative tolerance | As `Nufft_Scratch_Len` |
| Output | `Complex_Array` | of your data | The modes, from -N/2 up | Not empty |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Scratch_Len (Output'Length, Eps)` |

**Result:** `Output (i)` is the sum over the points of `Strengths (j) * e^(±i k Points (j))` with `k = i - Output'Length / 2`, to the tolerance `Eps`.

**Errors:** In this order: `Length` named `strengths`; `Invalid_Input` named `points` or `strengths` (not finite); `Invalid_Input` named `out` (empty); the errors of `Nufft_Scratch_Len`; `Length` named `scratch` (too short). Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Ln.Nufft1 (Points, Strengths, Plus, Eps, Output, Scratch));
      Show (Output (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.021256 0.857415
```

**Method:** Spread each strength on a fine grid with an exponential-of-semicircle kernel, take one FFT, then divide by the Fourier transform of the kernel.

### Nufft2

**In plain words:** Fast sum of type 2: from evenly spaced modes to scattered points.

**Call:** `Ln.Nufft2 (Points, Modes, Exponent, Eps, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Real_Array` | radians | Where to evaluate | Finite; period 2 pi |
| Modes | `Complex_Array` | of your data | The modes, from -N/2 up | Not empty; finite |
| Exponent | `Sign` | none | Sign of the exponent | |
| Eps | `Long_Float` or `Float` | none | Relative tolerance | As `Nufft_Scratch_Len` |
| Output | `Complex_Array` | of your data | One value for each point | Same length as Points |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Scratch_Len (Modes'Length, Eps)` |

**Result:** `Output (j)` is the sum over the modes of `Modes (i) * e^(±i k Points (j))` with `k = i - Modes'Length / 2`.

**Errors:** In this order: `Invalid_Input` named `points` or `modes`; `Length` named `out`; the errors of `Nufft_Scratch_Len`; `Length` named `scratch`. Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Ln.Nufft2 (Points, Modes, Plus, Eps, Output_6, Scratch));
      Show (Output_6 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
35.225133 2.378047
```

**Method:** Deconvolve the modes, take one FFT on the fine grid, then interpolate at each point with the same kernel.

### Nudft2_Direct

**In plain words:** The exact sum of type 2, term by term. Use it as a check of `Nufft2`.

**Call:** `Ln.Nudft2_Direct (Points, Modes, Exponent, Output)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Real_Array` | radians | Where to evaluate | Finite |
| Modes | `Complex_Array` | of your data | The modes | Not empty; finite |
| Exponent | `Sign` | none | Sign of the exponent | |
| Output | `Complex_Array` | of your data | One value for each point | Same length as Points |

**Result:** The same sum as `Nufft2`, without approximation. The angles use `Long_Float`.

**Errors:** In this order: `Invalid_Input` named `points`; `Invalid_Input` named `modes`; `Length` named `out`; `Invalid_Input` named `modes` when Modes is empty.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Ln.Nudft2_Direct (Points, Modes, Plus, Output_6));
      Show (Output_6 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
35.225133 2.378047
```

**Method:** The defining sum. Each point is reduced modulo 2 pi before the angle is formed.

### Nufft1_U

**In plain words:** `Nufft1` and the variance of each mode.

**Call:** `Ln.Nufft1_U (Points, Strengths, Std_Dev, Exponent, Eps, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points, Strengths, Exponent, Eps, Output | as `Nufft1` | | | |
| Std_Dev | `Input_Std_Dev` | of your data; radians | Standard uncertainties of strengths and points | One value for each, or one for all; finite; not negative |
| Variance | `Variance_Array` | square of your data | Variance of each mode | Same length as Output |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Scratch_Len (2 * N + 1, Eps)` |

**Result:** `Output` has the same bits as `Nufft1`. `Variance` holds the variance of Re, of Im and their covariance for each mode.

**Errors:** In this order: `Length` or `Invalid_Input` named `std_dev`; `Length` named `variance`; the scratch errors for 2 N + 1 modes; those of `Nufft1`. Output and Variance are unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Ln.Nufft1_U
           (Points, Strengths, Std, Plus, Eps, Output, Variance, Scratch));
      Show_Variance (Variance (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000637 0.000635 0.000006
```

**Method:** The strength part is exact: a second sum with squared weights at twice the frequency. The position part is the first derivative.

### Nufft2_U

**In plain words:** `Nufft2` and the variance of each output point.

**Call:** `Ln.Nufft2_U (Points, Modes, Std_Dev, Exponent, Eps, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points, Modes, Exponent, Eps, Output | as `Nufft2` | | | |
| Std_Dev | `Input_Std_Dev` | of your data; radians | Uncertainties of the modes and of the points | One value for each, or one for all; not negative |
| Variance | `Variance_Array` | square of your data | Variance of each output | Same length as Points |
| Scratch | `Complex_Array` | none | Work memory | As `Nufft2` |

**Result:** `Output` has the same bits as `Nufft2`.

**Errors:** In this order: `Length` or `Invalid_Input` named `std_dev`; `Length` named `variance`; those of `Nufft2`. Output and Variance are unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Ln.Nufft2_U
           (Points, Modes, Std, Plus, Eps, Output_6, Variance_6, Scratch));
      Show_Variance (Variance_6 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.001037 0.001345 -0.000359
```

**Method:** The mode part is exact. The position part is the first derivative.

### Nufft_Grid_Scratch_Len

**In plain words:** Tells how many complex work cells the two- and three-dimensional functions need.

**Call:** `Gr.Nufft_Grid_Scratch_Len (Shape, Eps)` returns a `Length_Result`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Shape | `Shape_Array` | count | Number of modes on each axis | Two or three axes; no axis is 0 |
| Eps | `Long_Float` or `Float` | none | Relative tolerance | As `Nufft_Scratch_Len` |

**Result:** `Value`: the cells of the fine grid plus the longest axis. All grid functions, also the `_U` forms, use this size.

**Errors:** `Invalid_Input` named `shape`: wrong count of axes, or an axis is 0. `Overflow` named `nufft_grid_scratch_len`: the size does not fit; use a smaller shape. `Invalid_Input` named `eps` and `modes`: as `Nufft_Scratch_Len`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Put_Line (Natural'Image (Gr.Nufft_Grid_Scratch_Len ([4, 4], Eps).Value));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
 1056
```

**Method:** The product of the fine grid length on each axis, plus the longest axis for the line transforms.

### Nufft1_2D

**In plain words:** Type 1 in two dimensions: scattered points on a plane to a grid of modes.

**Call:** `Gr.Nufft1_2D (Points, Strengths, Shape, Exponent, Eps, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Point_Array` | radians | One row for each point, two columns | Finite |
| Strengths | `Complex_Array` | of your data | One value for each point | Same count as rows |
| Shape | `Shape_2` | count | Modes on each axis | Not 0 |
| Exponent, Eps | `Sign`, real | none | As `Nufft1` | |
| Output | `Complex_Array` | of your data | Modes; the last axis varies fastest | Shape (1) * Shape (2) items |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Grid_Scratch_Len` |

**Result:** `Output (i)` is the sum over the points of `Strengths (j) * e^(±i k . Points (j))` with `k1 = i / Shape (2) - Shape (1) / 2` and the same for `k2`.

**Errors:** In this order: `Length` named `points` (not two columns); `Invalid_Input` named `shape`, or `Overflow`; `Length` named `strengths` and `out`; `Invalid_Input` named `points` and `strengths`; the scratch errors; `Length` named `scratch`. Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft1_2D
           (Points_2D, Strengths_4, [4, 4], Plus, Eps, Output_16, Scratch));
      Show (Output_16 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.434410 -0.448104
```

**Method:** Spread on a two-dimensional fine grid, take FFTs along each axis, then deconvolve on each axis.

### Nufft1_2D_U

**In plain words:** `Nufft1_2D` and the variance of each mode.

**Call:** `Gr.Nufft1_2D_U (Points, Strengths, Shape, Std_Dev, Exponent, Eps, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| As `Nufft1_2D` | | | | |
| Std_Dev | `Grid_Std_Dev` | of your data; radians | Uncertainties of strengths (one pair for each, or one for all) and of points (one row of 2 values) | Finite; not negative |
| Variance | `Variance_Array` | square of your data | Variance of each mode | Same length as Output |

**Result:** `Output` has the same bits as `Nufft1_2D`.

**Errors:** Those of `Nufft1_2D`; `Length` or `Invalid_Input` named `std_dev`; `Length` named `variance`. Outputs are unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft1_2D_U
           (Points_2D,
            Strengths_4,
            [4, 4],
            Grid_Std_2D,
            Plus,
            Eps,
            Output_16,
            Variance_16,
            Scratch));
      Show_Variance (Variance_16 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000403 0.000421 0.000006
```

**Method:** The strength part is exact. The position part is the first derivative: `(k p)**2` times the squared parts of the strength.

### Nufft2_2D

**In plain words:** Type 2 in two dimensions: a grid of modes to scattered points.

**Call:** `Gr.Nufft2_2D (Points, Modes, Shape, Exponent, Eps, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Point_Array` | radians | One row for each point, two columns | Finite |
| Modes | `Complex_Array` | of your data | The grid of modes | Shape (1) * Shape (2) items |
| Shape | `Shape_2` | count | Modes on each axis | Not 0 |
| Exponent, Eps | `Sign`, real | none | As `Nufft1` | |
| Output | `Complex_Array` | of your data | One value for each point | Same count as rows |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Grid_Scratch_Len` |

**Result:** `Output (j)` is the sum over the modes of `Modes (i) * e^(±i k . Points (j))`.

**Errors:** In this order: `Length` named `points`; `Invalid_Input` named `shape`, or `Overflow`; `Length` named `modes` and `out`; `Invalid_Input` named `points` and `modes`; the scratch errors; `Length` named `scratch`. Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft2_2D
           (Points_2D, Modes_16, [4, 4], Plus, Eps, Output_4, Scratch));
      Show (Output_4 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
8.253972 -0.508183
```

**Method:** Deconvolve, take FFTs on the fine grid, then interpolate at each point.

### Nufft2_2D_U

**In plain words:** `Nufft2_2D` and the variance of each output point.

**Call:** `Gr.Nufft2_2D_U (Points, Modes, Shape, Std_Dev, Exponent, Eps, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| As `Nufft2_2D` | | | | |
| Std_Dev | `Grid_Std_Dev` | of your data; radians | Uncertainties of modes and points | As `Nufft1_2D_U` |
| Variance | `Variance_Array` | square of your data | Variance of each output | Same length as Output |

**Result:** `Output` has the same bits as `Nufft2_2D`.

**Errors:** Those of `Nufft2_2D`; `Length` or `Invalid_Input` named `std_dev`; `Length` named `variance`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft2_2D_U
           (Points_2D,
            Modes_16,
            [4, 4],
            Grid_Std_2D,
            Plus,
            Eps,
            Output_4,
            Variance_4,
            Scratch));
      Show_Variance (Variance_4 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.001605 0.001608 0.000006
```

**Method:** The mode part is exact. The position part is the first derivative.

### Nufft1_3D

**In plain words:** Type 1 in three dimensions.

**Call:** `Gr.Nufft1_3D (Points, Strengths, Shape, Exponent, Eps, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Point_Array` | radians | One row for each point, three columns | Finite |
| Strengths | `Complex_Array` | of your data | One value for each point | Same count as rows |
| Shape | `Shape_3` | count | Modes on each axis | Not 0 |
| Exponent, Eps | `Sign`, real | none | As `Nufft1` | |
| Output | `Complex_Array` | of your data | Modes; the last axis varies fastest | Product of the shape |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Grid_Scratch_Len` |

**Result:** As `Nufft1_2D`, with three axes.

**Errors:** As `Nufft1_2D`, with three columns in Points.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft1_3D
           (Points_3D, Strengths_4, [4, 2, 2], Plus, Eps, Output_16, Scratch));
      Show (Output_16 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.163014 1.231239
```

**Method:** As `Nufft1_2D`, with a three-dimensional fine grid.

### Nufft1_3D_U

**In plain words:** `Nufft1_3D` and the variance of each mode.

**Call:** `Gr.Nufft1_3D_U (Points, Strengths, Shape, Std_Dev, Exponent, Eps, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| As `Nufft1_3D` | | | | |
| Std_Dev | `Grid_Std_Dev` | of your data; radians | Uncertainties; the point row has 3 values | Finite; not negative |
| Variance | `Variance_Array` | square of your data | Variance of each mode | Same length as Output |

**Result:** `Output` has the same bits as `Nufft1_3D`.

**Errors:** As `Nufft1_2D_U`, with three columns.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft1_3D_U
           (Points_3D,
            Strengths_4,
            [4, 2, 2],
            Grid_Std_3D,
            Plus,
            Eps,
            Output_16,
            Variance_16,
            Scratch));
      Show_Variance (Variance_16 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000412 0.000406 0.000004
```

**Method:** As `Nufft1_2D_U`.

### Nufft2_3D

**In plain words:** Type 2 in three dimensions.

**Call:** `Gr.Nufft2_3D (Points, Modes, Shape, Exponent, Eps, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Point_Array` | radians | One row for each point, three columns | Finite |
| Modes | `Complex_Array` | of your data | The grid of modes | Product of the shape |
| Shape | `Shape_3` | count | Modes on each axis | Not 0 |
| Exponent, Eps | `Sign`, real | none | As `Nufft1` | |
| Output | `Complex_Array` | of your data | One value for each point | Same count as rows |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Grid_Scratch_Len` |

**Result:** As `Nufft2_2D`, with three axes.

**Errors:** As `Nufft2_2D`, with three columns in Points.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft2_3D
           (Points_3D, Modes_16, [4, 2, 2], Plus, Eps, Output_4, Scratch));
      Show (Output_4 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
8.134916 -1.823250
```

**Method:** As `Nufft2_2D`, with a three-dimensional fine grid.

### Nufft2_3D_U

**In plain words:** `Nufft2_3D` and the variance of each output point.

**Call:** `Gr.Nufft2_3D_U (Points, Modes, Shape, Std_Dev, Exponent, Eps, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| As `Nufft2_3D` | | | | |
| Std_Dev | `Grid_Std_Dev` | of your data; radians | Uncertainties; the point row has 3 values | Finite; not negative |
| Variance | `Variance_Array` | square of your data | Variance of each output | Same length as Output |

**Result:** `Output` has the same bits as `Nufft2_3D`.

**Errors:** As `Nufft2_2D_U`, with three columns.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Gr.Nufft2_3D_U
           (Points_3D,
            Modes_16,
            [4, 2, 2],
            Grid_Std_3D,
            Plus,
            Eps,
            Output_4,
            Variance_4,
            Scratch));
      Show_Variance (Variance_4 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.001604 0.001627 0.000009
```

**Method:** As `Nufft2_2D_U`.

### Nufft3_Scratch_Len

**In plain words:** Tells how many complex work cells `Nufft3` needs.

**Call:** `Tg.Nufft3_Scratch_Len (Points, Targets, Eps)` returns a `Length_Result`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Point_Array` | radians | The points, one to three columns | Finite |
| Targets | `Point_Array` | 1 / radian | The frequencies, the same column count | Finite |
| Eps | `Long_Float` or `Float` | none | Relative tolerance | As `Nufft_Scratch_Len` |

**Result:** `Value`: the modes of the small grid, the cells of the Fourier grid and the longest axis.

**Errors:** `Invalid_Input` named `points`: not 1, 2 or 3 columns, or a value that is not finite. `Length` named `targets`: the column counts differ. `Invalid_Input` named `targets`: a value is not finite, or a range or phase is too large. `Overflow` named `nufft3_scratch_len`: a size does not fit; use fewer or closer points.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Put_Line
        (Natural'Image
           (Tg.Nufft3_Scratch_Len (Points_2D, Targets_2D, Eps).Value));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
 18361
```

**Method:** The size follows from the range of the points and of the targets and from the tolerance.

### Nufft3

**In plain words:** Type 3: from scattered points to any scattered frequencies that you pick.

**Call:** `Tg.Nufft3 (Points, Strengths, Targets, Exponent, Eps, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Point_Array` | radians | The points | One to three columns; finite |
| Strengths | `Complex_Array` | of your data | One value for each point | Same count as rows; finite |
| Targets | `Point_Array` | 1 / radian | The frequencies | Same column count as Points |
| Exponent, Eps | `Sign`, real | none | As `Nufft1` | |
| Output | `Complex_Array` | of your data | One value for each target | Same count as target rows |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft3_Scratch_Len` |

**Result:** `Output (k)` is the sum over the points of `Strengths (j) * e^(±i Targets (k) . Points (j))`.

**Errors:** In this order: `Length` named `strengths` and `out`; `Invalid_Input` named `strengths`; those of `Nufft3_Scratch_Len`; `Length` named `scratch`. Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Tg.Nufft3
           (Points_2D, Strengths_4, Targets_2D, Plus, Eps, Output_3, Scratch));
      Show (Output_3 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
-0.627719 -0.011927
```

**Method:** A Gaussian spread of the points on a grid, a Fourier sum of type 2 on the grid, then an interpolation at each target. A sum with at most 4096 terms uses the defining sum.

### Nufft3_U

**In plain words:** `Nufft3` and the variance of each target.

**Call:** `Tg.Nufft3_U (Points, Strengths, Targets, Std_Dev, Exponent, Eps, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| As `Nufft3` | | | | |
| Std_Dev | `Grid_Std_Dev` | of your data; radians | Uncertainties of strengths and points | One value for each, or one for all; not negative |
| Variance | `Variance_Array` | square of your data | Variance of each target | Same length as Output |

**Result:** `Output` has the same bits as `Nufft3`.

**Errors:** Those of `Nufft3`; `Length` or `Invalid_Input` named `std_dev`; `Length` named `variance`. Outputs are unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Tg.Nufft3_U
           (Points_2D,
            Strengths_4,
            Targets_2D,
            Grid_Std_2D,
            Plus,
            Eps,
            Output_3,
            Variance_3,
            Scratch));
      Put (Variance_3 (1).Re);
      New_Line;
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000400
```

**Method:** The strength part uses the squared uncertainties in a sum with the doubled targets. The position part is the first derivative.

### New_Plan

**In plain words:** Starts a plan for many one-dimensional transforms that share the same points.

**Call:** `Pl.New_Plan (P, N, Eps, Exponent, Layout, Scratch_Length)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P | `Plan1 (Capacity)` | none | The plan; `Capacity` is the most points it can hold | |
| N | `Natural` | count | Number of modes | At least 1 |
| Eps | real | none | Relative tolerance | As `Nufft_Scratch_Len` |
| Exponent | `Sign` | none | Sign of the exponent | |
| Layout | `Mode_Order` | none | `Rising` or `FFT` order of the modes | |
| Scratch_Length | `Natural` | count | Length of the scratch that you will give | At least `Nufft_Scratch_Len (N, Eps)` |

**Result:** The plan holds the settings. Set the points next.

**Errors:** `Invalid_Input` named `modes` (N is 0) or `eps` (out of range); `Length` named `scratch` (too short). Give valid values.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Pl.New_Plan (P, 8, Eps, Plus, Rising, Scratch'Length));
```

The call prints nothing when it succeeds. The next sections use the plan `P` of the example, declared as `P : Pl.Plan1 (6);`.

**Method:** The call checks the settings and stores them.

### Set_Points

**In plain words:** Gives a plan its points and sorts them into grid cells one time.

**Call:** `Pl.Set_Points (P, Points)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P | `Plan1` | none | A plan from `New_Plan` | |
| Points | `Real_Array` | radians | The points | Finite; at most `Capacity` |

**Result:** The plan keeps a copy of the points and the order of their grid cells.

**Errors:** `Invalid_Input` named `points`: a point is not finite. `Length` named `order`: more points than `Capacity`. On error the old points stay.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Pl.Set_Points (P, Points));
```

The call prints nothing when it succeeds.

**Method:** A stable sort on the grid cell of each point. Later calls then read the memory in order.

### Execute1

**In plain words:** Runs a type 1 transform with the points of the plan.

**Call:** `Pl.Execute1 (P, Strengths, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P | `Plan1` | none | A plan with points | |
| Strengths | `Complex_Array` | of your data | One value for each point | Same count as the points |
| Output | `Complex_Array` | of your data | The N modes in the mode order of the plan | N items |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Scratch_Len (N, Eps)` |

**Result:** As `Nufft1`. The values can differ in the last bits from `Nufft1`, because the sum has another order.

**Errors:** In this order: `Length` or `Invalid_Input` named `strengths` (or `points`); `Length` named `out`; `Length` named `scratch`. Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Pl.Execute1 (P, Strengths, Output, Scratch));
      Show (Output (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.021256 0.857415
```

**Method:** As `Nufft1`, with the points in the order of the grid cells.

### Execute2

**In plain words:** Runs a type 2 transform with the points of the plan.

**Call:** `Pl.Execute2 (P, Modes, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P | `Plan1` | none | A plan with points | |
| Modes | `Complex_Array` | of your data | N modes in the mode order of the plan | N items |
| Output | `Complex_Array` | of your data | One value for each point | Same count as the points |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Scratch_Len (N, Eps)` |

**Result:** As `Nufft2`.

**Errors:** In this order: `Length` or `Invalid_Input` named `modes`; `Length` named `out`; `Length` named `scratch`. Output is unchanged after an error.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Pl.Execute2 (P, Modes, Output_6, Scratch));
      Show (Output_6 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
35.225133 2.378047
```

**Method:** As `Nufft2`, with the points in the order of the grid cells.

### Execute1_U

**In plain words:** `Execute1` and the variance of each mode.

**Call:** `Pl.Execute1_U (P, Strengths, Std_Dev, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P, Strengths, Output | as `Execute1` | | | |
| Std_Dev | `Input_Std_Dev` | of your data; radians | Uncertainties | One value for each, or one for all; not negative |
| Variance | `Variance_Array` | square of your data | Variance of each mode, in the mode order of the plan | N items |
| Scratch | `Complex_Array` | none | Work memory | At least `Nufft_Scratch_Len (2 * N + 1, Eps)` |

**Result:** `Output` has the same bits as `Execute1`.

**Errors:** `Length` named `out` first, then those of `Nufft1_U`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Pl.Execute1_U (P, Strengths, Std, Output, Variance, Scratch));
      Show_Variance (Variance (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000637 0.000635 0.000006
```

**Method:** As `Nufft1_U`.

### Execute2_U

**In plain words:** `Execute2` and the variance of each output point.

**Call:** `Pl.Execute2_U (P, Modes, Std_Dev, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P, Modes, Output | as `Execute2` | | | |
| Std_Dev | `Input_Std_Dev` | of your data; radians | Uncertainties | Not negative |
| Variance | `Variance_Array` | square of your data | Variance of each point | Same count as the points |
| Scratch | `Complex_Array` | none | Work memory | As `Nufft2_U` |

**Result:** `Output` has the same bits as `Execute2`. The order of the modes must be `Rising`.

**Errors:** `Invalid_Input` named `mode_order` for `FFT` order (use `Rising`); then those of `Nufft2_U`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report (Pl.Execute2_U (P, Modes, Std, Output_6, Variance_6, Scratch));
      Show_Variance (Variance_6 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.001037 0.001345 -0.000359
```

**Method:** As `Nufft2_U`.

### Nufft1_Batch

**In plain words:** Makes a plan, sets the points and runs type 1 for many vectors of strengths in one call.

**Call:** `Pl.Nufft1_Batch (Points, Strengths, Setup, Order_Length, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Real_Array` | radians | The points | Finite |
| Strengths | `Complex_Array` | of your data | The vectors one after the other | Count times points |
| Setup | `Batch_Setup` | none | Count, exponent, tolerance and mode order | Count at least 1 |
| Order_Length | `Natural` | count | Length of the order buffer | At least the number of points |
| Output | `Complex_Array` | of your data | The results one after the other | Count times N |
| Scratch | `Complex_Array` | none | Work memory | As `Execute1` |

**Result:** Each vector gives the same bits as `Execute1` for it alone.

**Errors:** In this order: `Invalid_Input` named `count` (0); `Length` named `out` and `strengths`; `Overflow` named `batch` (the product does not fit); those of `New_Plan`, `Set_Points` and `Execute1`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Pl.Nufft1_Batch (Points, Strengths_12, Setup, 6, Output_16, Scratch));
      Show (Output_16 (9));
```

The example `Setup` is `(2, Plus, Eps, Rising)`: two vectors. The line shows the first mode of the second vector.

<!-- expected output of ricemath_nufft_example.adb -->
```text
-1.667430 2.951898
```

**Method:** One plan for all vectors; each vector is one `Execute1`.

### Nufft2_Batch

**In plain words:** Runs type 2 for many vectors of modes with the same points.

**Call:** `Pl.Nufft2_Batch (Points, Modes, Setup, Order_Length, Output, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| Points | `Real_Array` | radians | The points | Finite |
| Modes | `Complex_Array` | of your data | The vectors one after the other | Count times N |
| Setup | `Batch_Setup` | none | As `Nufft1_Batch` | |
| Order_Length | `Natural` | count | Length of the order buffer | At least the number of points |
| Output | `Complex_Array` | of your data | One result for each vector | Count times points |
| Scratch | `Complex_Array` | none | Work memory | As `Execute2` |

**Result:** Each result has one value for each point.

**Errors:** In this order: `Invalid_Input` named `count`; `Length` named `modes` and `out`; those of `New_Plan`, `Set_Points` and `Execute2`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Pl.Nufft2_Batch (Points, Modes_16, Setup, 6, Output_12, Scratch));
      Show (Output_12 (7));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
6.092509 -0.046081
```

**Method:** One plan; each vector is one `Execute2`.

### Nufft1_Batch_U

**In plain words:** `Nufft1_Batch` with one uncertainty for all vectors.

**Call:** `Pl.Nufft1_Batch_U (Points, Strengths, Std_Dev, Setup, Order_Length, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| As `Nufft1_Batch` | | | | |
| Std_Dev | `Input_Std_Dev` | of your data; radians | One set for all vectors | The point uncertainty must be 0 |
| Variance | `Variance_Array` | square of your data | One result of N items | N items |

**Result:** `Output` has the same bits as `Nufft1_Batch`.

**Errors:** `Invalid_Input` named `std_dev` for a point uncertainty that is not 0, then the list checks of `std_dev`, then those of `Nufft1_Batch`, `Length` named `variance` and `Execute1_U`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Pl.Nufft1_Batch_U
           (Points,
            Strengths_12,
            Std_Zero,
            Setup,
            6,
            Output_16,
            Variance,
            Scratch));
      Show_Variance (Variance (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000600 0.000600 0.000000
```

**Method:** As `Execute1_U` for the vectors.

### Nufft2_Batch_U

**In plain words:** `Nufft2_Batch` with one uncertainty for all vectors.

**Call:** `Pl.Nufft2_Batch_U (Points, Modes, Std_Dev, Setup, Order_Length, Output, Variance, Scratch)` returns a `Status`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| As `Nufft2_Batch` | | | | |
| Std_Dev | `Input_Std_Dev` | of your data; radians | One set for all vectors | The point uncertainty must be 0 |
| Variance | `Variance_Array` | square of your data | One result for the points | Same count as the points |

**Result:** `Output` has the same bits as `Nufft2_Batch`. The order must be `Rising`.

**Errors:** `Invalid_Input` named `std_dev` for a point uncertainty that is not 0, then those of `Nufft2_Batch`, `Invalid_Input` named `mode_order` for `FFT`, and `Execute2_U`.

**Example:**

<!-- code of ricemath_nufft_example.adb -->
```ada
      Report
        (Pl.Nufft2_Batch_U
           (Points,
            Modes_16,
            Std_Zero,
            Setup,
            6,
            Output_12,
            Variance_6,
            Scratch));
      Show_Variance (Variance_6 (1));
```

<!-- expected output of ricemath_nufft_example.adb -->
```text
0.000800 0.000800 0.000000
```

**Method:** As `Execute2_U` for the vectors.

## Errors

A function that can fail returns a `Status`. When `Ok` is true there is no error. When `Ok` is false, `Failure` is an `Error` with one of four kinds. Use `Message (Failure)` for the text.

| Kind | Fields | Cause | Fix |
|---|---|---|---|
| `Invalid_Input` | `Input_Name`, `Input_Reason` | An argument breaks a rule, for example a tolerance out of range or a value that is not finite | Read the name and the reason; correct the argument |
| `Length` | `Length_Name`, `Expected`, `Found` | A list has the wrong length | Give a list of the expected length |
| `Overflow` | `Function_Name` | A size does not fit in the integer type | Use a smaller problem |
| `Write` | none | The writer reported an error (kept for the Rust match) | None for normal use |

A function that returns an error leaves its output unchanged. The library raises no exception for bad input.

## Number types

The packages are generic over `type Real is digits <>`. Use `Float` or `Long_Float`. A complex number is the record `Complex` with `Re` and `Im`. A complex variance is the record `Complex_Variance` with the variance of `Re`, of `Im` and their `Covariance`. The tolerance range of `Float` is 1e-5 to 0.1. The range of `Long_Float` is 1e-12 to 0.1.

## Accuracy

The tolerance `Eps` is relative to the size of the output. The tests hold every result inside the tolerance of each fixture row from the Rust crate. A result is not bit-identical to the Rust result: the Ada run-time math functions differ from libm in the last bits. The variance of the strengths is exact. The variance of the positions uses the first derivative, so it is good when the uncertainty of a position times the largest mode is small against 1.

## Release notes

- 0.1.0: first version. Every public function of the Rust crate has an Ada form.

## Help

Write to info@ricemath.com. Say which function you called, the real type, and the text of the error.

## Technical notes

- The crate is `ricemath_nufft`. The root package is `Ricemath_Nufft`. The child packages are `Types`, `Float_Ops`, `Nudft`, `Line`, `Grid`, `Targets`, `Plan` and `Uncertainty`.
- The checks run with `tools/gate.sh`: build with warnings as errors, `gnatformat`, `gnatcheck`, `gnatprove` (silver) and the AUnit tests.
- These subprograms are public but are internal helpers, not the API: `Angle`, `Make_Nodes`, `Response`, `Stencil`, `Geometry`, `Work`, `Output_Len`, `Check_Inputs`, `Deviations`, `Interpolate`, `Coefficient`, `Mode_Plain`, `Epsilon`, `From_F64`, `To_F64`, `Is_Finite`, `Round`, `Sqrt`, `Cos`, `Ln`, `Exp`, `Sin_Cos`, `Atan2`, `Hypot`, `Transform`, `To_Text`, `Image`, `Invalid_Input_Error`, `Length_Error`, `Overflow_Error` and `Write_Error`.
- The crate has no state and no allocation in the transforms. You give the scratch memory.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
