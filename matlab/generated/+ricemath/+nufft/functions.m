function varargout = functions()
%FUNCTIONS Names of the bound functions.
%
%   Errors: none.
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('functions');
end
