function failures = run_tests(folder, required)
    % RUN_TESTS Run test() on every test_*.m file of a folder; return the failure count.
    %
    %   failures = run_tests()
    %   failures = run_tests(folder, required)
    %
    %   A required test file that is missing, a file with zero tests and an
    %   empty discovery each add one failure. The folder stays on the path
    %   after a test that changes the path (for example test_pkg).
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargin < 1
        folder = fileparts(mfilename('fullpath'));
    end
    if nargin < 2
        required = {'test_pkg', 'test_replay', 'test_shapes'};
    end
    files = dir(fullfile(folder, 'test_*.m'));
    names = cell(1, numel(files));
    for k = 1:numel(files)
        [~, names{k}] = fileparts(files(k).name);
    end
    failures = 0;
    if isempty(files)
        printf('no test files found in %s\n', folder);
        failures = 1;
    end
    for k = 1:numel(required)
        if ~any(strcmp(required{k}, names))
            printf('%s: missing\n', required{k});
            failures = failures + 1;
        end
    end
    for k = 1:numel(names)
        addpath(folder);
        [passed, total] = test(names{k}, 'quiet');
        printf('%s: %d of %d passed\n', names{k}, passed, total);
        failures = failures + (total - passed);
        if total < 1
            failures = failures + 1;
        end
    end
end
