function varargout = nudft2_direct(points, modes, sign_flag)
%NUDFT2_DIRECT Call nudft2_direct of the C library.
%
%   out = ricemath.nufft.nudft2_direct(points, modes, sign_flag)
%
%   Inputs:
%     points: real array, n rows of D columns, in radians
%     modes: complex vector of mode values
%     sign_flag: 0 for the minus sign, 1 for the plus sign
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     out: complex column vector (grid results in C order)
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('nudft2_direct', points, modes, ...
        sign_flag);
end
