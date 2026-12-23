function test_part1()
    % TEST_PART1 Octave tests of part 1: gateway, generated wrappers, errors, version.
    %
    %   Run with test test_part1. The expected bits come from one run of the Rust
    %   library through the C ABI; they are exact IEEE 754 values.
    %
    %   Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % grid_scratch_len_2d (module grid): 4160 hex bits of the double 8.
%! n = ricemath.nufft.grid_scratch_len_2d([8 8], 1e-6);
%! assert(n, 4160);

%!test
%! % scratch_len (module line): value from one Rust run.
%! assert(ricemath.nufft.scratch_len(8, 1e-6), 32);

%!test
%! % nudft1_direct (module direct): bits of the result from one Rust run.
%! o = ricemath.nufft.nudft1_direct([0.5; 1.0], [1+2i; 3-1i], 1, 3);
%! parts = reshape([real(o.'); imag(o.')], 1, []);
%! got = upper(sprintf('%016s', ''));
%! got = '';
%! b = typecast(parts, 'uint64');
%! for k = 1:numel(b)
%!   got = [got dec2hex(b(k), 16)]; %#ok<AGROW>
%! end
%! want = ['4004ED4D06AF227E' 'BFFC9FA4F51F5AD6' '4010000000000000' '3FF0000000000000' ...
%!         '40030C83140E25FC' '4010DFF33C8853BA'];
%! assert(got, want);

%!test
%! % polar: a 2 by 2 input keeps its shape; the amplitude is exact.
%! v = struct('re', 0.1 * ones(2), 'im', 0.1 * ones(2), 'covariance', zeros(2));
%! o = ricemath.nufft.polar([3+4i 1i; 2 1], v);
%! assert(size(o.amplitude), [2 2]);
%! assert(typecast(o.amplitude(1), 'uint64'), uint64(hex2dec('40140000') * 2^32));

%!test
%! % single input gives single output.
%! o = ricemath.nufft.nudft1_direct(single([0.5; 1.0]), single([1+2i; 3-1i]), 1, 3);
%! assert(class(o), 'single');

%!error <ricemath:nufft:invalid_input> ...
%! error('ricemath:nufft:invalid_input', 'x');

%!test
%! % An invalid eps throws its identifier.
%! id = '';
%! try
%!   ricemath.nufft.scratch_len(8, -1);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:nufft:invalid_input');

%!test
%! % version equals the version of Cargo.toml.
%! here = fileparts(mfilename('fullpath'));
%! text = fileread(fullfile(here, '..', '..', 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.nufft.version(), tok{1});

%!test
%! % every name of gen_mex.py --list has a wrapper.
%! here = fileparts(mfilename('fullpath'));
%! root = fullfile(here, '..', '..');
%! gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(['python3 -I ' gen ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(exist(['ricemath.nufft.' names{k}], 'file') ~= 0 || ...
%!          exist(fullfile(root, 'matlab', 'generated', '+ricemath', '+nufft', ...
%!                         [names{k} '.m']), 'file') == 2);
%! end
