/* The user-defined functions. One line each:
 *   XLL_UDF(C function name after rm_nufft_, Excel id, shape, type text, argument names, help)
 * The Excel name is NUFFT.<id>. The shapes are uncertainty, nudft, nudft_u and line.
 * The type text starts with the result type. Q is a range or a value, B is a number.
 * The last character $ marks the function as thread safe. A help text has at most 255 characters. */
XLL_UDF(polar, "POLAR", uncertainty, "QQQ$", "value,variance",
        "Amplitude and phase of a complex value, with standard uncertainties. value: real, imaginary part. variance: var real, var imaginary, covariance. Result row: amplitude, its std dev, phase (rad), its std dev (rad).")
XLL_UDF(nudft1_direct, "NUDFT1_DIRECT", nudft, "QQQBB$", "points,strengths,sign,out",
        "Direct non-uniform sum, one row per mode. points: positions in rad, one column. strengths: one row per point (real, imaginary). sign: -1 or 1. out: number of modes. Result: real, imaginary.")
XLL_UDF(nudft1_direct_u, "NUDFT1_DIRECT_U", nudft_u, "QQQQBB$", "points,strengths,std_dev,sign,out",
        "Direct non-uniform sum with variance. points: rad. strengths: (real, imaginary) rows. std_dev: one cell, or real and imaginary, in the unit of the strengths. sign: -1 or 1. out: modes. Result: re, im, var re, var im, covariance.")
XLL_UDF(nufft1, "NUFFT1", line, "QQQBBBB$", "points,strengths,sign,eps,out,scratch",
        "Fast non-uniform transform, one row per mode. points: rad. strengths: (real, imaginary) rows. sign: -1 or 1. eps: relative tolerance above 0. out: number of modes. scratch: working length in complex values. Result: real, imaginary.")
