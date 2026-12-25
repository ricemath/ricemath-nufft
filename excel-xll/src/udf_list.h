/* The user-defined functions. One line each:
 *   XLL_UDF(C function name after rm_nufft_, Excel id, shape, type text, argument names, help)
 * The Excel name is NUFFT.<id>. The shapes are uncertainty, len, grid_len2, grid_len3, len3_1, len3_2, len3_3, t3_1, t3_2, t3_3, t3_1_u, t3_2_u, t3_3_u, nudft, nudft_u, line, line_u, grid2, grid3, grid2_u,
 * grid3_u, batch and batch_u.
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
XLL_UDF(nufft2, "NUFFT2", line, "QQQBBBB$", "points,modes,sign,eps,out,scratch",
        "Fast transform from modes to points, one row per point. points: rad. modes: (re, im) rows. sign: -1 or 1. eps: tolerance above 0. out: number of points. scratch: working length in complex values. Result: real, imaginary.")
XLL_UDF(nudft2_direct, "NUDFT2_DIRECT", nudft, "QQQBB$", "points,modes,sign,out",
        "Direct sum from modes to points, one row per point. points: rad. modes: (re, im) rows. sign: -1 or 1. out: number of points. Result: real, imaginary.")
XLL_UDF(nufft1_u, "NUFFT1_U", line_u, "QQQQBBBBB$", "points,strengths,std_dev,sign,eps,out,variance,scratch",
        "Fast transform, variance. points: rad. strengths: (re, im) rows. std_dev: one cell, or re and im. sign: -1 or 1. eps: tolerance above 0. out: number of modes. variance: rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft2_u, "NUFFT2_U", line_u, "QQQQBBBBB$", "points,modes,std_dev,sign,eps,out,variance,scratch",
        "Fast transform, variance. points: rad. modes: (re, im) rows. std_dev: one cell, or re and im. sign: -1 or 1. eps: tolerance above 0. out: number of points. variance: rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft1_2d, "NUFFT1_2D", grid2, "QQQQBBBB$", "points,strengths,shape,sign,eps,out,scratch",
        "Fast 2D transform. points: rad, 2 per point. strengths: (re, im) rows. shape: 2 integers. sign: -1 or 1. eps: tolerance above 0. out: number of grid modes. scratch: complex values. Result: real, imaginary.")
XLL_UDF(nufft1_2d_u, "NUFFT1_2D_U", grid2_u, "QQQQQBBBB$", "points,strengths,shape,std_dev,sign,eps,buffers,scratch",
        "Fast 2D transform, variance. points: rad, 2 per point. strengths: (re, im) rows. shape: 2 integers. std_dev: one cell, or re and im. sign: -1 or 1. eps: above 0. buffers: result rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft2_2d, "NUFFT2_2D", grid2, "QQQQBBBB$", "points,modes,shape,sign,eps,out,scratch",
        "Fast 2D transform. points: rad, 2 per point. modes: (re, im) rows. shape: 2 integers. sign: -1 or 1. eps: tolerance above 0. out: number of points. scratch: complex values. Result: real, imaginary.")
XLL_UDF(nufft2_2d_u, "NUFFT2_2D_U", grid2_u, "QQQQQBBBB$", "points,modes,shape,std_dev,sign,eps,buffers,scratch",
        "Fast 2D transform, variance. points: rad, 2 per point. modes: (re, im) rows. shape: 2 integers. std_dev: one cell, or re and im. sign: -1 or 1. eps: above 0. buffers: result rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft1_3d, "NUFFT1_3D", grid3, "QQQQBBBB$", "points,strengths,shape,sign,eps,out,scratch",
        "Fast 3D transform. points: rad, 3 per point. strengths: (re, im) rows. shape: 3 integers. sign: -1 or 1. eps: tolerance above 0. out: number of grid modes. scratch: complex values. Result: real, imaginary.")
XLL_UDF(nufft1_3d_u, "NUFFT1_3D_U", grid3_u, "QQQQQBBBB$", "points,strengths,shape,std_dev,sign,eps,buffers,scratch",
        "Fast 3D transform, variance. points: rad, 3 per point. strengths: (re, im) rows. shape: 3 integers. std_dev: one cell, or re and im. sign: -1 or 1. eps: above 0. buffers: result rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft2_3d, "NUFFT2_3D", grid3, "QQQQBBBB$", "points,modes,shape,sign,eps,out,scratch",
        "Fast 3D transform. points: rad, 3 per point. modes: (re, im) rows. shape: 3 integers. sign: -1 or 1. eps: tolerance above 0. out: number of points. scratch: complex values. Result: real, imaginary.")
XLL_UDF(nufft2_3d_u, "NUFFT2_3D_U", grid3_u, "QQQQQBBBB$", "points,modes,shape,std_dev,sign,eps,buffers,scratch",
        "Fast 3D transform, variance. points: rad, 3 per point. modes: (re, im) rows. shape: 3 integers. std_dev: one cell, or re and im. sign: -1 or 1. eps: above 0. buffers: result rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft1_batch, "NUFFT1_BATCH", batch, "QQQQBB$", "points,strengths,setup,out,memory",
        "Several transforms on the same points. points: rad. strengths: (re, im) rows, one block per transform. setup: count, sign, eps, order (0 rising, 1 FFT). out: rows of result. memory: scratch, complex values. Result: real, imaginary.")
XLL_UDF(nufft1_batch_u, "NUFFT1_BATCH_U", batch_u, "QQQQQBBB$", "points,strengths,std_dev,setup,out,variance,memory",
        "Several transforms, with variance. points: rad. strengths: (re, im) rows. std_dev: one cell, or re and im. setup: count, sign, eps, order (0 rising, 1 FFT). out: rows. variance: rows. memory: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft2_batch, "NUFFT2_BATCH", batch, "QQQQBB$", "points,modes,setup,out,memory",
        "Several transforms on the same points. points: rad. modes: (re, im) rows, one block per transform. setup: count, sign, eps, order (0 rising, 1 FFT). out: rows of result. memory: scratch, complex values. Result: real, imaginary.")
XLL_UDF(nufft2_batch_u, "NUFFT2_BATCH_U", batch_u, "QQQQQBBB$", "points,modes,std_dev,setup,out,variance,memory",
        "Several transforms, with variance. points: rad. modes: (re, im) rows. std_dev: one cell, or re and im. setup: count, sign, eps, order (0 rising, 1 FFT). out: rows. variance: rows. memory: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(scratch_len, "SCRATCH_LEN", len, "QBB$", "n,eps",
        "Working length in complex values for a 1D transform. n: number of modes. eps: tolerance above 0. Result: one number.")
XLL_UDF(grid_scratch_len_2d, "GRID_SCRATCH_LEN_2D", grid_len2, "QQB$", "shape,eps",
        "Working length in complex values for a 2D transform. shape: 2 integers. eps: tolerance above 0. Result: one number.")
XLL_UDF(grid_scratch_len_3d, "GRID_SCRATCH_LEN_3D", grid_len3, "QQB$", "shape,eps",
        "Working length in complex values for a 3D transform. shape: 3 integers. eps: tolerance above 0. Result: one number.")
XLL_UDF(nufft3_scratch_len_1d, "NUFFT3_SCRATCH_LEN_1D", len3_1, "QQQB$", "points,targets,eps",
        "Working length in complex values for a 1D type 3 transform. points: rad, 1 per point. targets: 1 per target. eps: tolerance above 0. Result: one number.")
XLL_UDF(nufft3_1d, "NUFFT3_1D", t3_1, "QQQQBBBB$", "points,strengths,targets,sign,eps,out,scratch",
        "Fast 1D type 3 transform. points: 1 per point. strengths: (re, im) rows. targets: 1 per target. sign: -1 or 1. eps: tolerance above 0. out: number of targets. scratch: complex values. Result: real, imaginary.")
XLL_UDF(nufft3_1d_u, "NUFFT3_1D_U", t3_1_u, "QQQQQBBBB$", "points,strengths,targets,std_dev,sign,eps,buffers,scratch",
        "Fast 1D type 3 transform, variance. points: 1 per point. strengths: (re, im) rows. targets: 1 per target. std_dev: one cell, or re and im. sign: -1 or 1. eps: above 0. buffers: result rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft3_scratch_len_2d, "NUFFT3_SCRATCH_LEN_2D", len3_2, "QQQB$", "points,targets,eps",
        "Working length in complex values for a 2D type 3 transform. points: rad, 2 per point. targets: 2 per target. eps: tolerance above 0. Result: one number.")
XLL_UDF(nufft3_2d, "NUFFT3_2D", t3_2, "QQQQBBBB$", "points,strengths,targets,sign,eps,out,scratch",
        "Fast 2D type 3 transform. points: 2 per point. strengths: (re, im) rows. targets: 2 per target. sign: -1 or 1. eps: tolerance above 0. out: number of targets. scratch: complex values. Result: real, imaginary.")
XLL_UDF(nufft3_2d_u, "NUFFT3_2D_U", t3_2_u, "QQQQQBBBB$", "points,strengths,targets,std_dev,sign,eps,buffers,scratch",
        "Fast 2D type 3 transform, variance. points: 2 per point. strengths: (re, im) rows. targets: 2 per target. std_dev: one cell, or re and im. sign: -1 or 1. eps: above 0. buffers: result rows. scratch: complex values. Result: re, im, var re, var im, cov.")
XLL_UDF(nufft3_scratch_len_3d, "NUFFT3_SCRATCH_LEN_3D", len3_3, "QQQB$", "points,targets,eps",
        "Working length in complex values for a 3D type 3 transform. points: rad, 3 per point. targets: 3 per target. eps: tolerance above 0. Result: one number.")
XLL_UDF(nufft3_3d, "NUFFT3_3D", t3_3, "QQQQBBBB$", "points,strengths,targets,sign,eps,out,scratch",
        "Fast 3D type 3 transform. points: 3 per point. strengths: (re, im) rows. targets: 3 per target. sign: -1 or 1. eps: tolerance above 0. out: number of targets. scratch: complex values. Result: real, imaginary.")
XLL_UDF(nufft3_3d_u, "NUFFT3_3D_U", t3_3_u, "QQQQQBBBB$", "points,strengths,targets,std_dev,sign,eps,buffers,scratch",
        "Fast 3D type 3 transform, variance. points: 3 per point. strengths: (re, im) rows. targets: 3 per target. std_dev: one cell, or re and im. sign: -1 or 1. eps: above 0. buffers: result rows. scratch: complex values. Result: re, im, var re, var im, cov.")
