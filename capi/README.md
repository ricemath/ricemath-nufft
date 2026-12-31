# C library

The C API has no allocation or stored state.
See [the C API page](../docs/c-api.md) for the build and buffer rules.

## Number types

Plain functions take `double`. Functions with `_f32` take and give `float`.
Use a value that fits in `float` before a call. A larger finite `double`
converted to `float` can become infinity. Invalid accuracy values are errors.

The scalar `rm_nufft_scratch_len_ratio` takes `rm_ratio { num, den }`.
It rounds a non-integral ratio once to `double`. A zero denominator is an error.
An integral ratio that `double` cannot hold exactly is an error.
The output is an exact `rm_ratio` with denominator 1.
A result whose numerator does not fit in `int64_t` is an overflow error.

`rm_nufft_scratch_len_i64` takes `int64_t` for its real input.
C changes an `int64_t` to `double` with no message, even above 2^53.
This form checks the integer first. An `int32_t` goes into it with no loss.
The accuracy must be between 0 and 1, so an integer accuracy is always an error.

Examples (each call returns a status and writes the output only on success):

```c
size_t length;
rm_ratio exact;
rm_nufft_scratch_len(16, 1e-9, &length, NULL);
rm_nufft_scratch_len_f32(16, 1e-4f, &length, NULL);
rm_nufft_scratch_len_ratio(16, (rm_ratio){1, 1000000000}, &exact, NULL);
rm_nufft_scratch_len_i64(16, 1, &exact, NULL);
```

The first and third calls give the same count. The third output has denominator 1.
The second call gives the count at single precision. The last call returns
`RM_NUFFT_INVALID_INPUT` and leaves `exact` unchanged.

### Forms that the C binding cannot carry

All listed functions have their `f32` form. The following groups have no C
ratio or integer form. Their present binding has no conversion buffer for
ratio arrays or structures. Conversion would need storage that the library
cannot allocate. Existing floating buffers retain their types.

| Functions in the shared list | Reason |
|---|---|
| `nudft1_direct`, `nudft2_direct`, `nufft1`, `nufft2` | No conversion buffer for point arrays and complex values. |
| `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` | No conversion buffer for point arrays and complex values. |
| `nufft1_batch`, `nufft2_batch` | No conversion buffer for point arrays, complex values, and batch setup. |
| `nufft_grid_scratch_len` | Ratio and integer forms are absent from the shared list; the const dimension is not retained. |
| `nufft3_scratch_len`, `nufft3` | Ratio and integer forms are absent from the shared list; the const dimension is not retained. |
| `polar` | Ratio and integer forms are absent from the shared list; inputs are complex values and a covariance structure. |
