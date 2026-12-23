function test_errors()
    % TEST_ERRORS Octave tests of the one-output and two-output error forms.
    %
    %   Run with test test_errors. The fixtures hold no error row, so each
    %   kind that the C library can report here comes from an invalid call.
    %
    %   Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % invalid_input, one output form: throws with the kind in the identifier.
%! try
%!   ricemath.nufft.nufft1([0.5; 1.0], [1; 2], 1, -1, 4);
%!   error('no error thrown');
%! catch e
%!   assert(e.identifier, 'ricemath:nufft:invalid_input');
%! end

%!test
%! % invalid_input, two output form: no throw, r is [], err holds the fields.
%! [r, err] = ricemath.nufft.nufft1([0.5; 1.0], [1; 2], 1, -1, 4);
%! assert(isempty(r));
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid_input');
%! assert(ischar(err.message) && ~isempty(err.message));
%! assert(ischar(err.name) && ~isempty(err.name));
%! assert(ischar(err.reason));

%!test
%! % length, one output form.
%! try
%!   ricemath.nufft.nufft1([0.5; 1.0], [1; 2; 3], 1, 1e-9, 4);
%!   error('no error thrown');
%! catch e
%!   assert(e.identifier, 'ricemath:nufft:length');
%! end

%!test
%! % length, two output form: the detail has expected and found.
%! [r, err] = ricemath.nufft.nufft1([0.5; 1.0], [1; 2; 3], 1, 1e-9, 4);
%! assert(isempty(r));
%! assert(err.status, 2);
%! assert(err.kind_name, 'length');
%! assert(isfield(err, 'expected') && isfield(err, 'found'));
%! assert(err.expected ~= err.found);

%!test
%! % success in the two output form: err is [].
%! [r, err] = ricemath.nufft.nufft1([0.5; 1.0], [1; 2], 1, 1e-9, 4);
%! assert(isempty(err));
%! assert(numel(r), 4);

%!test
%! % a function with two results has the error struct as third output.
%! [a, b, err] = ricemath.nufft.nufft1_u([0.5; 1.0], [1; 2], [0.1; 0.1], [0.1; 0.1], 1, -1, 4);
%! assert(isempty(a) && isempty(b));
%! assert(err.status, 1);
