# Methods: grid

The grid functions use the same kernel, width and response as the one-dimensional ones (see line.md). One
axis has the length of `nufft_scratch_len(2 n + 1, eps)` for its `n` modes.

## nufft_grid_scratch_len

What it calculates: the number of complex scratch elements for the grid functions of 2 and 3 dimensions. It is a definition of a size.

Equation: `len = cells + line`, with `cells = product over axes of L_a`, `line = max over axes of L_a`, and
`L_a = nufft_scratch_len(2 n_a + 1, eps)`.

Steps of the code: it rejects an axis of zero modes. For each axis it forms `2 n + 1` with checked arithmetic
and calls `nufft_scratch_len`; so the errors of `eps` come from there. It multiplies the axis lengths with checked
arithmetic and adds `line`; an overflow gives `Error::Overflow`.

Range and errors: `Error::InvalidInput` for `eps` or an empty axis; `Error::Overflow` for a size that does not fit.

Source: this repository. It is a helper.

## nufft1_2d

What it calculates: type 1 on a grid of `shape = [n0, n1]` modes: `out = sum_j c_j e^(s i (k0 x0_j + k1 x1_j))`
with `k_a = i_a - n_a/2`.

Steps of the code: `validate` checks lengths, finite values, `eps` and the scratch size before any output changes.
`execute` splits the scratch into the grid (`cells`) and one line. `spread` adds each point with the product of the
one-dimensional kernel weights to the grid; the FFT then runs along each axis with the sign. For each output the
mode cell is read (negative modes wrap) and divided by the product of the responses of the axes.

Range and errors: as `nufft1`. The output is unchanged on error.

Source: the method of Dutt and Rokhlin 1993 and Greengard and Lee 2004 with the kernel of Barnett, Magland and af Klinteberg 2019, as recalled; no text was read.

## nufft2_2d

What it calculates: type 2 on a grid of modes: the sum at each point of the modes times `e^(s i (k0 x0 + k1 x1))`.

Steps of the code: `modes` divides each mode by the product of the responses, puts it in its wrapped cell, and runs
the FFT along each axis. `interpolate` then adds the kernel-weighted cells around each point.

Range and errors: as `nufft1_2d`.

Source: as `nufft1_2d`; no text was read.

## nufft1_3d

What it calculates: as `nufft1_2d` with three axes, `shape = [n0, n1, n2]`.

Steps of the code: the same function `execute` runs with `D = 3`: the same `spread`, the FFT along three axes and
the division by the product of three responses.

Range and errors: as `nufft1_2d`.

Source: as `nufft1_2d`; no text was read.

## nufft2_3d

What it calculates: as `nufft2_2d` with three axes.

Steps of the code: the same function `execute` with `D = 3` and `type_one = false`: `modes`, the FFT along three
axes, and `interpolate`.

Range and errors: as `nufft1_2d`.

Source: as `nufft1_2d`; no text was read.
