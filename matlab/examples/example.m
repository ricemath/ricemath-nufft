% EXAMPLE Typical calls of ricemath.nufft and one error in the two output form.
%
%   Run the script after addpath of matlab/src, matlab/generated and the MEX file.
%
%   Copyright (c) 2026 Kevin J. Rice

pts = [0.0; 0.5];
vals = [1; 1];
d = ricemath.nufft.nudft1_direct(pts, vals, 1, 3);
fprintf('nudft1_direct: %.12g %.12g %.12g\n', real(d));
f = ricemath.nufft.nufft1(pts, vals, 1, 1e-9, 4);
fprintf('nufft1: count %d, first %.6f\n', numel(f), abs(f(1)));
m = ricemath.nufft.nufft2(pts, [1; 2; 3], 1, 1e-9);
fprintf('nufft2: count %d, real of first %.6f\n', numel(m), real(m(1)));
n = ricemath.nufft.scratch_len(8, 1e-6);
fprintf('scratch_len: positive %d\n', n > 0);
p = ricemath.nufft.polar(3 + 4i, struct('re', 0.01, 'im', 0.01, 'covariance', 0));
fprintf('polar: amplitude %.12g\n', p.amplitude);
[r, err] = ricemath.nufft.nufft1([0.5; 1.0], [1; 2], 1, -1, 4);
fprintf('error: empty %d, kind %s, status %d\n', isempty(r), err.kind_name, err.status);
