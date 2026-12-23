function varargout = nufft3_1d_u(points, strengths, std_strengths, std_points, targets, ...
        sign_flag, eps)
%NUFFT3_1D_U Call nufft3_1d_u of the C library.
%
%   [out, variance] = ricemath.nufft.nufft3_1d_u(points, strengths, std_strengths,
%          std_points, targets, sign_flag, eps)
%
%   Inputs:
%     points: real array, n rows of D columns, in radians
%     strengths: complex vector, one value for each point
%     std_strengths: complex vector, one item or one for each sample
%     std_points: real array, one row or one row for each point, in radians
%     targets: real array, n rows of D columns
%     sign_flag: 0 for the minus sign, 1 for the plus sign
%     eps: relative accuracy, real scalar
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     out: complex column vector (grid results in C order)
%     variance: struct with re, im and covariance columns
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('nufft3_1d_u', points, strengths, ...
        std_strengths, std_points, targets, sign_flag, eps);
end
