function varargout = nufft2_3d(points, modes, shape, sign_flag, eps)
%NUFFT2_3D Call nufft2_3d of the C library.
%
%   out = ricemath.nufft.nufft2_3d(points, modes, shape, sign_flag, eps)
%
%   Inputs:
%     points: real array, n rows of D columns, in radians
%     modes: complex vector of mode values
%     shape: vector of D positive integers (grid size)
%     sign_flag: 0 for the minus sign, 1 for the plus sign
%     eps: relative accuracy, real scalar
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     out: complex column vector (grid results in C order)
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('nufft2_3d', points, modes, shape, ...
        sign_flag, eps);
end
