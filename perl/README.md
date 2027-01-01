# Perl NUFFT bindings

`Math::RiceMath::Nufft` binds the C library with FFI::Platypus.
The full reference and example are in [docs/perl.md](../docs/perl.md).

| Function | Rule |
|---|---|
| `nufft_grid_scratch_len($shape, $eps)` | Returns the scratch length for a shape with two or three axes. This binds `grid_scratch_len_2d` and `grid_scratch_len_3d`. |
| `nufft3_scratch_len($points, $targets, $eps)` | Returns the type 3 scratch length in one, two or three dimensions. |
| `nufft3($points, $strengths, $targets, $sign, $eps, $out, $scratch)` | Transforms sources to arbitrary target frequencies. |
| `nufft3_u($points, $strengths, $targets, $std_dev, $sign, $eps, $buffers, $scratch)` | Returns the same values and their variance. |

For two or three dimensions, give one coordinate row per source and per target.
Each row must have the same width, from one to three.
For one dimension, flat lists also work.
An empty set takes its dimension from the other set. Two empty sets use one dimension.
The `_f32` twins use C `float` values.

`$strengths` holds `[re, im]` pairs. `$std_dev` has `strengths` and `points` keys.
Position deviations have one row per source, or one row for all sources.
`$buffers` has `out` and `variance` keys. Each variance is `[re, im, covariance]`.
The caller supplies each output and scratch list at its required length.
Errors throw a `Math::RiceMath::Nufft::Error` object. Invalid row widths throw a Perl error.

The replay tests run with `prove -I perl/lib -r perl/t`.
Set `RICEMATH_NUFFT_LIB` to the built C library and `RICEMATH_NUFFT_RESULTS` to the
output of the fixture-results example. `t/04-targets.t` reads the saved API rows
from `tests/data/plain_api.tsv` and their inputs from `tests/plain_api.rs`.
