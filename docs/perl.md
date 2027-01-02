# Perl library

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

## In plain words

The Perl module `Math::RiceMath::Nufft` adds up waves at points that are not evenly spaced, and it does this fast. You choose the accuracy. The module can also tell you how uncertain each result is. It calls the C library, so the results have the same bits as the Rust core.

## Install

Install the module:

```sh
cpanm Math::RiceMath::Nufft
```

If the registry does not have this version, build it from the source. Build the C library, then use the module from the repository:

```text
cargo build --release -p ricemath-nufft-capi
cd perl
perl Makefile.PL
make test
```

The module needs `FFI::Platypus` 2.00 or later. The tests need `Test2::V0`. Set `RICEMATH_NUFFT_LIB` to the path of the shared library when it is not in `target/release/`.

## Quick start

The script below does five calls and catches one error. It is `perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Nufft qw(polar nudft1_direct nudft2_direct nufft_scratch_len nufft1);

# 1. Polar form of one complex value with its variance.
my $p = polar( [ 3.0, 4.0 ], [ 0.01, 0.01, 0.0 ] );
printf "amplitude %.3f\n", $p->{amplitude};

# 2. Exact sum of type 1 for three points.
my @points    = ( 0.0, 0.5, 1.0 );
my @strengths = ( [ 1.0, 0.0 ], [ 0.0, 1.0 ], [ 1.0, 1.0 ] );
my @exact     = map { [ 0.0, 0.0 ] } 1 .. 4;
nudft1_direct( \@points, \@strengths, 1, \@exact );
printf "direct mode %d: %.3f %.3f\n", $_, @{ $exact[$_] } for 0 .. 3;

# 3. Exact sum of type 2.
my @values = map { [ 0.0, 0.0 ] } @points;
nudft2_direct( \@points, [ [ 1.0, 0.0 ], [ 0.0, 0.0 ], [ 1.0, 0.0 ], [ 0.0, 0.0 ] ], 1, \@values );
printf "type 2 point 0: %.3f %.3f\n", @{ $values[0] };

# 4. Fast transform of type 1 and the scratch length.
my $len     = nufft_scratch_len( 4, 1e-9 );
my @scratch = map { [ 0.0, 0.0 ] } 1 .. $len;
my @fast    = map { [ 0.0, 0.0 ] } 1 .. 4;
nufft1( \@points, \@strengths, 1, 1e-9, \@fast, \@scratch );
printf "fast mode 0: %.3f %.3f\n", @{ $fast[0] };

# 5. An error: the number of points differs from the number of strengths.
my @out = map { [ 0.0, 0.0 ] } 1 .. 4;
eval { nudft1_direct( \@points, [ [ 1.0, 0.0 ] ], 1, \@out ); 1 } or do {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Nufft::Error') ) {
        print 'caught ', $error->kind_name, "\n";
    }
    else {
        croak $error;
    }
};

1;
```

Run it with `perl -Iperl/lib perl/examples/example.pl`. The output is:

<!-- expected output of perl/examples/example.pl -->

```text
amplitude 5.000
direct mode 0: 2.335 -0.785
direct mode 1: 2.861 0.576
direct mode 2: 2.000 2.000
direct mode 3: 0.219 2.259
type 2 point 0: 2.000 0.000
fast mode 0: 2.335 -0.785
caught Length
```

## Functions

Each function has a twin with the suffix `_f32` that works on `float` values. Import the names that you need: `use Math::RiceMath::Nufft qw(nufft1);`.

| Function | What it does |
|---|---|
| `polar`, `polar_f32` | Turn one value and its variance into an amplitude and a phase. |
| `nudft1_direct`, `nudft1_direct_f32` | Add the waves of type 1 with the slow, exact sum. |
| `nudft1_direct_u`, `nudft1_direct_u_f32` | The exact sum of type 1, with the variance of each value. |
| `nudft2_direct`, `nudft2_direct_f32` | The exact sum of type 2. |
| `nufft_scratch_len`, `nufft_scratch_len_f32` | Give the length of the scratch list for n modes. |
| `nufft1`, `nufft1_f32` | The fast transform of type 1. |
| `nufft2`, `nufft2_f32` | The fast transform of type 2. |
| `nufft1_u`, `nufft1_u_f32` | The fast transform of type 1, with variance. |
| `nufft2_u`, `nufft2_u_f32` | The fast transform of type 2, with variance. |
| `nufft_grid_scratch_len`, `nufft_grid_scratch_len_f32` | Give the scratch length for a grid of 2 or 3 axes. |
| `nufft3_scratch_len`, `nufft3_scratch_len_f32` | Give the scratch length for type 3. |
| `nufft3`, `nufft3_f32` | The transform of type 3: the values at the targets. |
| `nufft3_u`, `nufft3_u_f32` | Type 3 with variance. |
| `nufft1_batch`, `nufft1_batch_f32` | Type 1 for many vectors that share the points. |
| `nufft2_batch`, `nufft2_batch_f32` | Type 2 for many vectors that share the points. |
| `nufft1_batch_u`, `nufft1_batch_u_f32` | Batch of type 1, with variance. |
| `nufft2_batch_u`, `nufft2_batch_u_f32` | Batch of type 2, with variance. |
| `nufft1_2d`, `nufft1_2d_f32` | The grid transform of type 1 in 2 dimensions. |
| `nufft2_2d`, `nufft2_2d_f32` | The grid transform of type 2 in 2 dimensions. |
| `nufft1_2d_u`, `nufft1_2d_u_f32` | Type 1 in 2 dimensions, with variance. |
| `nufft2_2d_u`, `nufft2_2d_u_f32` | Type 2 in 2 dimensions, with variance. |
| `nufft1_3d`, `nufft1_3d_f32` | The grid transform of type 1 in 3 dimensions. |
| `nufft2_3d`, `nufft2_3d_f32` | The grid transform of type 2 in 3 dimensions. |
| `nufft1_3d_u`, `nufft1_3d_u_f32` | Type 1 in 3 dimensions, with variance. |
| `nufft2_3d_u`, `nufft2_3d_u_f32` | Type 2 in 3 dimensions, with variance. |

### `polar`

**In plain words:** Turn one value and its variance into an amplitude and a phase. The twin `polar_f32` does the same with `float` values.

**Call:** `polar( $value, $variance )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | [re, im] | same as data | One complex value. | Finite |
| `variance` | array ref | same as data squared | The list for the variance of each result, as [re, im, covariance]. | Same length as out |

**Result:** A hash ref with amplitude, amplitude_std_dev, phase and phase_std_dev.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms and calls `polar`.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nudft1_direct`

**In plain words:** Add the waves of type 1 with the slow, exact sum. The twin `nudft1_direct_f32` does the same with `float` values.

**Call:** `nudft1_direct( $points, $strengths, $sign, $out )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms and calls `nudft1_direct`.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nudft1_direct_u`

**In plain words:** The exact sum of type 1, with the variance of each value. The twin `nudft1_direct_u_f32` does the same with `float` values.

**Call:** `nudft1_direct_u( $points, $strengths, $std_dev, $sign, $out, $variance )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `variance` | array ref | same as data squared | The list for the variance of each result, as [re, im, covariance]. | Same length as out |

**Result:** 1; the call fills out and variance.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nudft2_direct`

**In plain words:** The exact sum of type 2. The twin `nudft2_direct_f32` does the same with `float` values.

**Call:** `nudft2_direct( $points, $modes, $sign, $out )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms and calls `nudft2_direct`.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft_scratch_len`

**In plain words:** Give the length of the scratch list for n modes. The twin `nufft_scratch_len_f32` does the same with `float` values.

**Call:** `nufft_scratch_len( $n, $eps )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | modes | Number of modes. | At least 1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms and calls `nufft_scratch_len`.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1`

**In plain words:** The fast transform of type 1. The twin `nufft1_f32` does the same with `float` values.

**Call:** `nufft1( $points, $strengths, $sign, $eps, $out, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms and calls `nufft1`.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2`

**In plain words:** The fast transform of type 2. The twin `nufft2_f32` does the same with `float` values.

**Call:** `nufft2( $points, $modes, $sign, $eps, $out, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1_u`

**In plain words:** The fast transform of type 1, with variance. The twin `nufft1_u_f32` does the same with `float` values.

**Call:** `nufft1_u( $points, $strengths, $std_dev, $sign, $eps, $out, $variance, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `variance` | array ref | same as data squared | The list for the variance of each result, as [re, im, covariance]. | Same length as out |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out and variance.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2_u`

**In plain words:** The fast transform of type 2, with variance. The twin `nufft2_u_f32` does the same with `float` values.

**Call:** `nufft2_u( $points, $modes, $std_dev, $sign, $eps, $out, $variance, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `variance` | array ref | same as data squared | The list for the variance of each result, as [re, im, covariance]. | Same length as out |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out and variance.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft_grid_scratch_len`

**In plain words:** Give the scratch length for a grid of 2 or 3 axes. The twin `nufft_grid_scratch_len_f32` does the same with `float` values.

**Call:** `nufft_grid_scratch_len( $shape, $eps )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft3_scratch_len`

**In plain words:** Give the scratch length for type 3. The twin `nufft3_scratch_len_f32` does the same with `float` values.

**Call:** `nufft3_scratch_len( $points, $targets, $eps )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `targets` | array ref of numbers | radians | The frequencies where you want the result. | Finite |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft3`

**In plain words:** The transform of type 3: the values at the targets. The twin `nufft3_f32` does the same with `float` values.

**Call:** `nufft3( $points, $strengths, $targets, $sign, $eps, $out, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `targets` | array ref of numbers | radians | The frequencies where you want the result. | Finite |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft3_u`

**In plain words:** Type 3 with variance. The twin `nufft3_u_f32` does the same with `float` values.

**Call:** `nufft3_u( $points, $strengths, $targets, $std_dev, $sign, $eps, $buffers, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `targets` | array ref of numbers | radians | The frequencies where you want the result. | Finite |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `buffers` | hash ref with out and variance | same as data | The lists that the call fills. | Right lengths |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills buffers.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1_batch`

**In plain words:** Type 1 for many vectors that share the points. The twin `nufft1_batch_f32` does the same with `float` values.

**Call:** `nufft1_batch( $points, $strengths, $setup, $out, $memory )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `setup` | hash ref: count, sign, eps, mode_order | none | Set-up of the batch. | mode_order is rising or fft |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `memory` | hash ref: order, scratch | none | Work memory of the batch. | Right lengths |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2_batch`

**In plain words:** Type 2 for many vectors that share the points. The twin `nufft2_batch_f32` does the same with `float` values.

**Call:** `nufft2_batch( $points, $modes, $setup, $out, $memory )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `setup` | hash ref: count, sign, eps, mode_order | none | Set-up of the batch. | mode_order is rising or fft |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `memory` | hash ref: order, scratch | none | Work memory of the batch. | Right lengths |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1_batch_u`

**In plain words:** Batch of type 1, with variance. The twin `nufft1_batch_u_f32` does the same with `float` values.

**Call:** `nufft1_batch_u( $points, $strengths, $std_dev, $setup, $out, $variance, $memory )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `setup` | hash ref: count, sign, eps, mode_order | none | Set-up of the batch. | mode_order is rising or fft |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `variance` | array ref | same as data squared | The list for the variance of each result, as [re, im, covariance]. | Same length as out |
| `memory` | hash ref: order, scratch | none | Work memory of the batch. | Right lengths |

**Result:** 1; the call fills out and variance.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2_batch_u`

**In plain words:** Batch of type 2, with variance. The twin `nufft2_batch_u_f32` does the same with `float` values.

**Call:** `nufft2_batch_u( $points, $modes, $std_dev, $setup, $out, $variance, $memory )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `setup` | hash ref: count, sign, eps, mode_order | none | Set-up of the batch. | mode_order is rising or fft |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `variance` | array ref | same as data squared | The list for the variance of each result, as [re, im, covariance]. | Same length as out |
| `memory` | hash ref: order, scratch | none | Work memory of the batch. | Right lengths |

**Result:** 1; the call fills out and variance.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1_2d`

**In plain words:** The grid transform of type 1 in 2 dimensions. The twin `nufft1_2d_f32` does the same with `float` values.

**Call:** `nufft1_2d( $points, $strengths, $shape, $sign, $eps, $out, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2_2d`

**In plain words:** The grid transform of type 2 in 2 dimensions. The twin `nufft2_2d_f32` does the same with `float` values.

**Call:** `nufft2_2d( $points, $modes, $shape, $sign, $eps, $out, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1_2d_u`

**In plain words:** Type 1 in 2 dimensions, with variance. The twin `nufft1_2d_u_f32` does the same with `float` values.

**Call:** `nufft1_2d_u( $points, $strengths, $shape, $std_dev, $sign, $eps, $buffers, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `buffers` | hash ref with out and variance | same as data | The lists that the call fills. | Right lengths |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills buffers.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2_2d_u`

**In plain words:** Type 2 in 2 dimensions, with variance. The twin `nufft2_2d_u_f32` does the same with `float` values.

**Call:** `nufft2_2d_u( $points, $modes, $shape, $std_dev, $sign, $eps, $buffers, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `buffers` | hash ref with out and variance | same as data | The lists that the call fills. | Right lengths |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills buffers.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1_3d`

**In plain words:** The grid transform of type 1 in 3 dimensions. The twin `nufft1_3d_f32` does the same with `float` values.

**Call:** `nufft1_3d( $points, $strengths, $shape, $sign, $eps, $out, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2_3d`

**In plain words:** The grid transform of type 2 in 3 dimensions. The twin `nufft2_3d_f32` does the same with `float` values.

**Call:** `nufft2_3d( $points, $modes, $shape, $sign, $eps, $out, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `out` | array ref | same as data | The list that the call fills in place. | Length that the result needs |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills out.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft1_3d_u`

**In plain words:** Type 1 in 3 dimensions, with variance. The twin `nufft1_3d_u_f32` does the same with `float` values.

**Call:** `nufft1_3d_u( $points, $strengths, $shape, $std_dev, $sign, $eps, $buffers, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `strengths` | array ref of [re, im] | same as data | The values at the points. | One pair for each point |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `buffers` | hash ref with out and variance | same as data | The lists that the call fills. | Right lengths |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills buffers.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

### `nufft2_3d_u`

**In plain words:** Type 2 in 3 dimensions, with variance. The twin `nufft2_3d_u_f32` does the same with `float` values.

**Call:** `nufft2_3d_u( $points, $modes, $shape, $std_dev, $sign, $eps, $buffers, $scratch )`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | array ref of numbers (grid: rows of 2 or 3 numbers) | radians | The sample points. | Finite; one for each strength or mode |
| `modes` | array ref of [re, im] | same as data | The Fourier modes. | Length of the mode list |
| `shape` | array ref of integers | modes | Number of modes on each axis. | 2 or 3 axes |
| `std_dev` | hash ref with strengths and points | same as data | The standard deviation of each value and of each point. | One entry per item |
| `sign` | integer | none | Sign of the exponent. | 1 or -1 |
| `eps` | number | relative | The accuracy that you ask for. | Greater than 0 |
| `buffers` | hash ref with out and variance | same as data | The lists that the call fills. | Right lengths |
| `scratch` | array ref | none | Work memory. Get its length from a scratch length function. | Length from the scratch function |

**Result:** 1; the call fills buffers.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Nufft::Error::Length` | A list has the wrong length. | Give a list of the length in the Limits column. |
| `Math::RiceMath::Nufft::Error::InvalidInput` | A number is not valid. | Give finite numbers and a valid sign or eps. |

**Example:** the Quick start script shows the argument forms.

**Method:** The call packs the lists, calls the C function and unpacks the result.

## Errors

A call with a non-zero C status throws an object of a subclass of `Math::RiceMath::Nufft::Error`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`. A missing shared library throws `LibraryNotFound`. Use `->isa` to test the class. The object has `status`, `kind`, `kind_name`, `field`, `reason`, `expected` and `found`.

## Number types

Perl numbers are `double`. The `_f32` functions pack the values as `float`.

## Accuracy

The fast functions meet the `eps` that you give. The direct functions are exact sums.

## Release notes

The module is at version 0.1.0.

## Help

See [docs/c-api.md](c-api.md) for the C library and the error details.

## Technical notes

The dist is `perl/`. It binds the C library with FFI::Platypus. The gate runs `perl -c`, `podchecker`, `perlcritic` (severity 3), `perltidy` and `prove -r perl/t`. A lint exception is written as `## no critic (Policy::Name) -- reason`. The test `perl/t/20-docs.t` keeps the script and its output equal to this document.

## Type 3 coordinate rows

`nufft3`, `nufft3_u` and `nufft3_scratch_len` select the C function from the
coordinate width. Give rows of two values for 2D or three values for 3D.
Each source and target row must have the same width. Flat lists select 1D.
An empty set takes the width of the other set. Two empty sets select 1D.
The `_f32` twins follow the same rule.
For `nufft3_u`, give position deviations as rows of that width.

`nufft_grid_scratch_len` selects the 2D or 3D grid scratch call from the shape.
See [the Perl summary](../perl/README.md) for these calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
