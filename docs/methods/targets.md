# Methods: targets

## nufft3_scratch_len

What it calculates: the number of complex scratch elements for type 3 in 1, 2 or 3 dimensions. It is a definition of a size.

Equation: `needed = cells + modes + max_a(fft_a)`. For each axis, `h = min(pi/4 / sr, max(xr, 1))` when the
target range `sr` is above 0, else `max(xr, 1)`; `xr` is the half range of the points. `shape_a = 2 ceil(xr/h + radius + 2) + 1`
and `fft_a = next_power_of_two(2 shape_a)`. `cells` is the product of the `fft_a`, `modes` the product of the `shape_a`.
`log = -ln(eps * 1e-4)`, `alpha = pi^2 / (2 log)`, `radius = ceil(sqrt(1.25 log / alpha)) + 1`.

Steps of the code: it rejects a dimension other than 1, 2, 3, an `eps` outside the limits and a non-finite coordinate. It then evaluates
the formulas above for each axis with checked arithmetic.

Range and errors: `Error::InvalidInput` naming `points`, `targets` or `eps` (also for a range product or a phase that is too large, or a grid of 2^32 cells or more);
`Error::Overflow` is not used here.

Source: this repository. It is a helper.

## nufft3

What it calculates: type 3: `out[k] = sum_j c_j e^(s i p_j . s_k)` from scattered points `p_j` to scattered target frequencies `s_k`.

Steps of the code:
1. If `points.len() * targets.len() <= 4096` it adds the direct sum for each target.
2. Otherwise `spread` shifts each point by the centre of the points, multiplies the strength by a phase,
   and adds it with the kernel to the mode array.
3. `type_two` places the modes in an FFT grid, runs the FFT along each axis, and the code interpolates the
   grid at each target with the kernel, multiplies by the product of `1 / response` and a shift phase.

Range and errors: as `nufft3_scratch_len`; an `out` of the wrong length is an `Error::Length`.

Source: the method of Dutt and Rokhlin 1993 and Greengard and Lee 2004 with the kernel of Barnett, Magland and af Klinteberg 2019, as recalled; no text was read.
