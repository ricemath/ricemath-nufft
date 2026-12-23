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
    %   One output form: a C status becomes an error with the identifier
    %   ricemath:nufft:<kind>.
    %
    %   Two output form: [r, err] = f(...) never throws for a C status. Then r is
    %   [] and err is a struct with the fields status, kind_name, message and the
    %   set fields of the detail (name, reason, and expected and found for a
    %   length error). On success err is []. A function with two results has the
    %   struct as its third output.
    %
    %   Copyright (c) 2026 Kevin J. Rice

    n_result = 1 + double(strcmp(name(max(end - 1, 1):end), '_u'));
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
    want_err = nargout > n_result;
    if want_err
        varargout = cell(1, n_result + 1);
        try
            [varargout{1:n_result}] = ricemath_nufft_mex(name, args{:});
            varargout{n_result + 1} = [];
        catch caught
            err = status_struct(caught);
            if isempty(err)
                rethrow(caught);
            end
            varargout = [repmat({[]}, 1, n_result), {err}];
            return
        end
    else
        [varargout{1:max(nargout, 1)}] = ricemath_nufft_mex(name, args{:});
    end
    if use_single
        for k = 1:min(numel(varargout), n_result)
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

function err = status_struct(caught)
    % STATUS_STRUCT Build the error struct of a C status; [] for any other error.
    err = [];
    parts = strsplit(caught.identifier, ':');
    kinds = {'invalid_input', 'length', 'overflow', 'null_pointer', 'internal'};
    if numel(parts) ~= 3 || ~strcmp(strjoin(parts(1:2), ':'), 'ricemath:nufft')
        return
    end
    status = find(strcmp(kinds, parts{3}));
    if isempty(status)
        return
    end
    err = struct('status', status, 'kind_name', parts{3}, 'message', caught.message);
    tokens = regexp(caught.message, '^([^:]*): (.*?)(?: \(expected (\d+), found (\d+)\))?$', ...
                    'tokens', 'once');
    if isempty(tokens)
        return
    end
    err.name = tokens{1};
    err.reason = tokens{2};
    if numel(tokens) >= 4 && ~isempty(tokens{3})
        err.expected = str2double(tokens{3});
        err.found = str2double(tokens{4});
    end
end
