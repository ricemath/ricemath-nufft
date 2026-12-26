# Methods: uncertainty

## polar

What it calculates: the amplitude and the phase of a complex value, each with its standard uncertainty.

Equation: `A = hypot(re, im)`, `phi = atan2(im, re)` in radians. With `c = re/A`, `s = im/A` and the variances
`V_re`, `V_im`, `V_c` (covariance): `var(A) = c^2 V_re + s^2 V_im + 2 c s V_c` (the code names it `along`) and
`var(phi) = (s^2 V_re + c^2 V_im - 2 c s V_c) / A^2` (`across` over `A^2`). Derivation: the first derivatives of `A` and `phi` are
`(c, s)` and `(-s, c)/A` with respect to `(re, im)`; the first-order variance is `g^T V g` with `V` the 2x2 covariance matrix.

Steps of the code:
1. It returns an error if `re` or `im` of the value is not finite, or if a variance is negative or not finite.
2. It forms the larger eigenvalue `largest = (V_re + V_im)/2 + hypot((V_re - V_im)/2, V_c)`. If `A^2 <= largest` the value is
   zero within its uncertainty and it returns an error.
3. It computes `along` and `across` as above and takes the square roots; a result that is not above zero gives 0.
4. It divides the phase part by `A`.

Range and errors: `Error::InvalidInput` naming `value` or `variance`. The first-order rule is accurate when the
uncertainty is small against the amplitude.

Source: derived here from the equations above. See also propagation of uncertainty and atan2.
