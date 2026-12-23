function varargout = nufft2_2d_u(points, modes, std_strengths, std_points, shape, ...
        sign_flag, eps)
%NUFFT2_2D_U Call nufft2_2d_u of the C library.
%
%   [out, variance] = ricemath.nufft.nufft2_2d_u(points, modes, std_strengths, std_points,
%          shape, sign_flag, eps)
%
%   Inputs:
%     points: real array, n rows of D columns, in radians
%     modes: complex vector of mode values
%     std_strengths: complex vector, one item or one for each sample
%     std_points: real array, one row or one row for each point, in radians
%     shape: vector of D positive integers (grid size)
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

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('nufft2_2d_u', points, modes, ...
        std_strengths, std_points, shape, sign_flag, eps);
end
