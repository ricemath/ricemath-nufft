# Methods: nudft

## nudft1_direct

What it calculates: the type 1 transform by its defining sum, the slow reference of `nufft1`.

Equation: `out[i] = sum over j of strengths[j] e^(s i k x_j)` with `k = i - n/2`, `n = out.len()` (integer
division), `x_j = points[j]` in radians, and `s = -1` for `Sign::Minus`, `+1` for `Sign::Plus`.

Steps of the code:
1. It checks that `strengths` has the length of `points`, that `out` is not empty and that `out.len()` fits in 32
   bits. Then it checks that every point and every strength is finite. Any failure returns an error before `out` changes.
2. For each output index `i` it forms `k = i - n/2` in the type `T`.
3. It adds `strengths[j] * unit(k, x_j, sign)` over all points, starting at zero, in the order of `points`. `unit`
   is the complex number `e^(s i k x)` of the library.
There is no series, iteration or stop rule. The work is `points.len() * out.len()`.

Range and errors: `Error::Length` for a wrong length of `strengths` or `out`; `Error::InvalidInput` for a value
that is not finite. With no points every output is zero.

Source: this is the definition of the type 1 sum. See also the page on the non-uniform discrete Fourier transform.

## nudft1_direct_u

What it calculates: the same sum, and the variance of each output when the inputs have independent standard uncertainties.

Equation: let `w_j = e^(s i k x_j)` and `t_j = c_j w_j`. The sum is linear in `c_j`. For independent errors
`a_j` in Re c_j and `b_j` in Im c_j: `var(Re y) = sum (a_j^2 Re(w_j)^2 + b_j^2 Im(w_j)^2)`, `var(Im y) = sum (a_j^2
Im(w_j)^2 + b_j^2 Re(w_j)^2)`, `cov = sum (a_j^2 - b_j^2) Re(w_j) Im(w_j)`. These follow from `Re y = sum Re(c) Re(w) - Im(c) Im(w)`
and `Im y = sum Re(c) Im(w) + Im(c) Re(w)` and the rule `var(sum u_j) = sum var(u_j)` for independent terms.
For a position error `p_j` the derivative of `t_j` with respect to `x_j` is `i s k t_j`. The code uses
`d = -k p Im(t_j)`, `e = k p Re(t_j)` (the sign `s` only changes the sign of both, so squares and products do not
change) and adds `d^2`, `e^2` and `d e` to the three sums. This is a first-order term: it holds when `k p` is small
against 1.

Steps of the code:
1. It checks that each list of uncertainties has one item per point or one item, and that each value is finite and
   not negative (`std_dev`, `point_std_dev`), and that `variance` has the length of `out`.
2. It calls `nudft1_direct` for `out`, so the values have the same bits.
3. For each `k` it adds the three terms of every point; a list with one item is repeated for every point.

Range and errors: the errors of `nudft1_direct`, and `Error::Length` or `Error::InvalidInput` naming `std_dev`,
`point_std_dev` or `variance`. A std_dev of zeros gives variance zero.

Source: derived here from the equations above (variance of a sum of independent terms; first derivative for the positions).
