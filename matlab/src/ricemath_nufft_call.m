function varargout = ricemath_nufft_call(name, varargin)
    % RICEMATH_NUFFT_CALL Call the MEX gateway for a ricemath.nufft function.
    %
    %   [out, ...] = ricemath_nufft_call(name, arg1, arg2, ...)
    %
    %   The wrappers in the package ricemath.nufft call this function. It keeps no
    %   state and does no numeric work. When one numeric argument is of class
    %   single, it calls the f32 export and gives single results. All other input
    %   goes to the C library as double.
    %
    %   A C status becomes an error with the identifier ricemath:nufft:<kind>.
    %
    %   Copyright (c) 2026 Kevin J. Rice

    args = varargin;
    use_single = false;
    for k = 1:numel(args)
        if isa(args{k}, 'single')
            use_single = true;
        end
        args{k} = as_class(args{k}, 'double');
    end
    if use_single
        name = [name '_f32'];
    end
    [varargout{1:max(nargout, 1)}] = ricemath_nufft_mex(name, args{:});
    if use_single
        for k = 1:numel(varargout)
            varargout{k} = as_class(varargout{k}, 'single');
        end
    end
end

function x = as_class(x, cls)
    % AS_CLASS Convert a numeric array, or the numeric fields of a struct.
    if isstruct(x)
        names = fieldnames(x);
        for k = 1:numel(names)
            x.(names{k}) = as_class(x.(names{k}), cls);
        end
    elseif isnumeric(x)
        x = cast(x, cls);
    end
end
