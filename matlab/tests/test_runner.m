function test_runner()
    % TEST_RUNNER Octave test: the runner rejects missing tests and empty discovery.
    %
    %   Copyright (c) 2026 Kevin J. Rice

end

%!test
%! work = tempname();
%! mkdir(work);
%! cleaner = onCleanup(@() rmdir(work, 's'));
%! assert(run_tests(work, {}) > 0);

%!test
%! work = tempname();
%! mkdir(work);
%! cleaner = onCleanup(@() rmdir(work, 's'));
%! fid = fopen(fullfile(work, 'test_dummy.m'), 'w');
%! fprintf(fid, 'function test_dummy()\nend\n%%!test\n%%! assert(true);\n');
%! fclose(fid);
%! assert(run_tests(work, {}), 0);
%! assert(run_tests(work, {'test_missing'}) > 0);

%!test
%! work = tempname();
%! mkdir(work);
%! cleaner = onCleanup(@() rmdir(work, 's'));
%! fid = fopen(fullfile(work, 'test_none.m'), 'w');
%! fprintf(fid, 'function test_none()\nend\n');
%! fclose(fid);
%! assert(run_tests(work, {}) > 0);
