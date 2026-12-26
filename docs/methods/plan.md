# Methods: plan

## Plan1::new

What it calculates: it makes no transform. It stores `n`, `eps`, `sign`, the mode order and the two buffers of the caller. It is a definition.

Steps of the code: it calls `work(scratch, n, eps)`, which checks `eps`, `n > 0` and that `scratch` has at least `nufft_scratch_len(n, eps)` cells. On success it stores the values with an empty point list.

Range and errors: `Error::InvalidInput` naming `modes` or `eps`; `Error::Length` naming `scratch`.

Source: this repository.

## Plan1::set_points

What it calculates: the order of the points by grid cell, for the later `execute` calls. It is a definition.

Steps of the code: it checks that all points are finite and that `order` holds at least `points.len()` items. It sets
`order[i] = i` and sorts the prefix by `cell_of(x, len)` (an unstable sort by the grid cell of each point). Then it stores the points. On error the old points stay.

Range and errors: `Error::InvalidInput` naming `points`; `Error::Length` naming `order`.

Source: this repository.

## Plan1::execute1

What it calculates: type 1 as `nufft1`, in the order of the plan.

Steps of the code: it checks lengths, sets the grid to zero, and for each point in the sorted order adds its strength with the kernel weights. It runs the FFT, then reads each
mode with `coefficient` (division by the response) and writes it at `i` for `ModeOrder::Rising` or at `(i + n - n/2) mod n` for `ModeOrder::Fft`.

Range and errors: `Error::Length` naming `strengths`, `out`; the values can differ in the last bits from `nufft1` because of the sorted order.

Source: as `nufft1`; no text was read.

## Plan1::execute2

What it calculates: type 2 as `nufft2`, with the mode order of the plan.

Steps of the code: it reads the modes in the plan order, divides by the response, places them, runs the FFT and interpolates at each point with the kernel.

Range and errors: as `Plan1::execute1`.

Source: as `nufft1`; no text was read.

## nufft1_batch

What it calculates: `count` type 1 transforms with the same points.

Steps of the code: it rejects `count = 0`, takes `n = out.len() / count`, checks that `out` has `count * n` items and `strengths` has `count * points.len()` items (`Error::Length`, or `Error::Overflow` for a product that does not fit), makes a `Plan1`, calls `set_points` one time and calls `execute1` for each vector `k` with the slice `strengths[k * points.len() .. (k + 1) * points.len()]`.

Range and errors: `Error::InvalidInput` naming `count`; `Error::Length` naming `out` or `strengths`; the errors of `Plan1`.

Source: as `nufft1`; no text was read.

## nufft2_batch

What it calculates: `count` type 2 transforms with the same points.

Steps of the code: as `nufft1_batch` with `n = modes.len() / count`, `execute2` for each vector and `out` of `count * points.len()` items.

Range and errors: as `nufft1_batch`.

Source: as `nufft1`; no text was read.
