function varargout = polar(value, variance)
%POLAR Call polar of the C library.
%
%   [out, variance] = ricemath.nufft.polar(value, variance)
%
%   Inputs:
%     value: complex array
%     variance: struct with the real fields re, im and covariance
%   A single input calls the f32 export and gives single output.
%   Outputs:
%     out: struct with amplitude, amplitude_std_dev, phase, phase_std_dev
%   Errors:
%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,
%     length, overflow, null_pointer, internal).
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('polar', value, variance);
end
