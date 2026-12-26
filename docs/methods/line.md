# Methods: line

The one-dimensional functions share the following steps.

Grid and kernel: the kernel is `exp(2.3 w (sqrt(1 - t^2) - 1))` with `t = 2 d / w` for the grid distance `d`,
and 0 for `|t| >= 1`; `w` is the kernel width. The width starts at 7 and grows by 1 for each factor 10 that `eps` is below
0.1 (`threshold` starts at 0.1, is multiplied by 0.1 while it is above `eps * 1.000001`). The grid length is
`2 * next_power_of_two(max(n, w))`. The correction of each mode is `1 / response(k)`. `response` is the Fourier integral of the kernel by the trapezoid rule at 257 nodes.

## nufft_scratch_len

What it calculates: the number of complex scratch elements for `n` modes and the tolerance `eps`. It is a definition of a size.

Equation: `len = 2 * next_power_of_two(max(n, w))`, with `w` as above.

Steps of the code: it rejects `eps` that is not finite or is outside `[1e-12, 0.1]` (f64) or `[1e-5, 0.1]` (f32), and `n = 0`.
It finds `w` by the loop above. It rounds up to a power of two with checked arithmetic, doubles, and requires that
the result fits in 32 bits.

Range and errors: `Error::InvalidInput` naming `eps` or `modes`; `Error::Overflow` when the size does not fit.
For `nufft1_u` and `nufft2_u` the caller asks for `2 n + 1` modes.

Source: this repository. It is a helper.

## nufft1

What it calculates: type 1 in one dimension, `out[i] = sum_j c_j e^(s i k x_j)`, `k = i - n/2`, to the accuracy `eps`.

Steps of the code:
1. It checks lengths and that points and strengths are finite, and that `out` is not empty.
2. It takes the first `len` cells of `scratch` (error `scratch` if too short) and sets them to zero.
3. For each point it reduces `x` modulo `2 pi`, finds the cell, and adds `c_j * kernel` to the `w + 1` nearest cells (indices wrap).
4. It runs the private FFT of the grid with the sign.
5. For each mode `k` it reads the cell `k` (negative `k` wrap to the end) and multiplies by `1 / response(k)`.
There is no iteration and no stop rule. The accuracy comes from the width `w`.

Range and errors: `eps` as above; lengths above `2^32 - 1` are errors. `out` is unchanged on error.

Source: the method is the one of Dutt and Rokhlin 1993 and Greengard and Lee 2004 with the kernel of Barnett, Magland and af Klinteberg 2019, as recalled. No text of these papers was read: the function stays in the gap list.

## nufft2

What it calculates: type 2 in one dimension, `out[j] = sum_i modes[i] e^(s i k x_j)`, `k = i - n/2`.

Steps of the code:
1. It checks lengths and finite values.
2. `mode_grid` sets the grid to zero, puts `modes[i] / response(k)` at the cell of `k` (wrapped), and runs the FFT with the sign.
3. For each point `interpolate` adds the grid cells of the `w + 1` nearest cells times the kernel weight.

Range and errors: as `nufft1`.

Source: as `nufft1`; no text was read.

## nudft2_direct

What it calculates: the type 2 transform by its defining sum, the reference of `nufft2`.

Equation: `out[j] = sum over i of modes[i] e^(s i k x_j)`, `k = i - n/2`, `n = modes.len()`; it is a Fourier series at the point `x_j`.

Steps of the code: it checks lengths and that points and modes are finite, that `modes` is not empty and its
length fits in 32 bits. It then adds the terms for each point in the order of the modes. No iteration. The work is `points.len() * modes.len()`.

Range and errors: `Error::Length` or `Error::InvalidInput` naming `out`, `points` or `modes`. The output is unchanged on error.

Source: this is the defining sum. See also Fourier series.
