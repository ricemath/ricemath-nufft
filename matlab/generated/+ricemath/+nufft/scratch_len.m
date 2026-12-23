function varargout = scratch_len(n, eps)
%SCRATCH_LEN Call scratch_len of the C library.
%
%   len = ricemath.nufft.scratch_len(n, eps)
%
%   Inputs:
%     n: number of modes, real scalar
%     eps: relative accuracy, real scalar
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     len: scratch length in complex items
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('scratch_len', n, eps);
end
