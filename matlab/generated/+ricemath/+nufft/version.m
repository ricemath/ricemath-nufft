function varargout = version()
%VERSION Version of the library.
%
%   Errors: none.
%
%   Copyright (c) 2026 Kevin J. Rice

    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('version');
end
