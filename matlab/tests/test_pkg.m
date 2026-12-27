function test_pkg()
    % TEST_PKG Octave test: build the package, install it in a temporary prefix, call it.
    %
    %   Run with test test_pkg. The test needs the MEX file on the path. It
    %   removes every folder that it makes.
    %
    %   Copyright (c) 2026 Kevin J. Rice

end

%!function remove_tree(folder)
%! if exist(folder, 'dir') == 7
%!   confirm_recursive_rmdir(false, 'local');
%!   rmdir(folder, 's');
%! end
%!endfunction

%!test
%! saved_path = path();
%! path_guard = onCleanup(@() path(saved_path));
%! mex_file = which('ricemath_nufft_mex');
%! assert(~isempty(mex_file));
%! matlab_dir = fileparts(fileparts(which('test_pkg')));
%! addpath(fullfile(matlab_dir, 'pkg'));
%! work = tempname();
%! cleaner = onCleanup(@() remove_tree(work));
%! mkdir(work);
%! prefix = fullfile(work, 'prefix');
%! mkdir(prefix);
%! old_prefix = pkg('prefix');
%! restore = onCleanup(@() pkg('prefix', old_prefix));
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(exist(tarball, 'file'), 2);
%! pkg('prefix', fullfile(prefix, 'pkgs'), fullfile(prefix, 'archs'));
%! pkg('local_list', fullfile(prefix, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-nufft');
%! out = ricemath.nufft.nudft1_direct([0.0; 0.5], [1; 1], 1, 3);
%! assert(real(out(2)), 2, 1e-12);
%! pkg('unload', 'ricemath-nufft');
%! pkg('uninstall', 'ricemath-nufft');
