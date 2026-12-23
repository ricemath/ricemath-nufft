function varargout = nufft3_scratch_len_3d(points, targets, eps)
%NUFFT3_SCRATCH_LEN_3D Call nufft3_scratch_len_3d of the C library.
%
%   len = ricemath.nufft.nufft3_scratch_len_3d(points, targets, eps)
%
%   Inputs:
%     points: real array, n rows of D columns, in radians
%     targets: real array, n rows of D columns
%     eps: relative accuracy, real scalar
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     len: scratch length in complex items
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('nufft3_scratch_len_3d', points, ...
        targets, eps);
end
