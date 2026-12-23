function varargout = nufft1_batch_u(points, strengths, std_strengths, std_points, count, ...
        sign_flag, eps, mode_order, n_modes)
%NUFFT1_BATCH_U Call nufft1_batch_u of the C library.
%
%   [out, variance] = ricemath.nufft.nufft1_batch_u(points, strengths, std_strengths,
%          std_points, count, sign_flag, eps, mode_order, n_modes)
%
%   Inputs:
%     points: real array, n rows of D columns, in radians
%     strengths: complex vector, one value for each point
%     std_strengths: complex vector, one item or one for each sample
%     std_points: real array, one row or one row for each point, in radians
%     count: number of vectors, real scalar (1 or more)
%     sign_flag: 0 for the minus sign, 1 for the plus sign
%     eps: relative accuracy, real scalar
%     mode_order: 0 for rising order, 1 for FFT order
%     n_modes: number of output modes, real scalar
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     out: complex column vector (grid results in C order)
%     variance: struct with re, im and covariance columns
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('nufft1_batch_u', points, ...
        strengths, std_strengths, std_points, count, sign_flag, eps, mode_order, n_modes);
end
