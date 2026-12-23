function varargout = nufft2_batch(points, modes, count, sign_flag, eps, mode_order)
%NUFFT2_BATCH Call nufft2_batch of the C library.
%
%   out = ricemath.nufft.nufft2_batch(points, modes, count, sign_flag, eps, mode_order)
%
%   Inputs:
%     points: real array, n rows of D columns, in radians
%     modes: complex vector of mode values
%     count: number of vectors, real scalar (1 or more)
%     sign_flag: 0 for the minus sign, 1 for the plus sign
%     eps: relative accuracy, real scalar
%     mode_order: 0 for rising order, 1 for FFT order
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     out: complex column vector (grid results in C order)
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('nufft2_batch', points, modes, ...
        count, sign_flag, eps, mode_order);
end
