function varargout = grid_scratch_len_3d(shape, eps)
%GRID_SCRATCH_LEN_3D Call grid_scratch_len_3d of the C library.
%
%   len = ricemath.nufft.grid_scratch_len_3d(shape, eps)
%
%   Inputs:
%     shape: vector of D positive integers (grid size)
%     eps: relative accuracy, real scalar
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     len: scratch length in complex items
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('grid_scratch_len_3d', shape, eps);
end
