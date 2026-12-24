function test_docs()
    % TEST_DOCS Octave tests that keep docs/matlab.md equal to the example and the exports.
    %
    %   Run with test test_docs. It needs the MEX file on the path.
    %
    %   Copyright (c) 2026 Kevin J. Rice

end

%!function root = repo_root()
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%!endfunction

%!test
%! % The text block after the marker equals the output of the example.
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! tok = regexp(doc, ['<!-- expected output of matlab/examples/example.m -->\n```text\n' ...
%!                    '(.*?)\n```'], 'tokens', 'once');
%! assert(~isempty(tok), 'marker or text block missing in docs/matlab.md');
%! want = strsplit(tok{1}, "\n");
%! script = fullfile(root, 'matlab', 'examples', 'example.m');
%! got = strsplit(strtrim(evalc(['source(''' script ''')'])), "\n");
%! assert(numel(got), numel(want), 'the example prints another number of lines');
%! for k = 1:numel(want)
%!   if ~strcmp(strtrim(got{k}), strtrim(want{k}))
%!     error('docs/matlab.md output line %d differs: want "%s", got "%s"', k, want{k}, got{k});
%!   end
%! end

%!test
%! % The matlab block of the Quick start equals the script.
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! tok = regexp(doc, '## Quick start.*?```matlab\n(.*?)```', 'tokens', 'once');
%! assert(~isempty(tok), 'matlab block missing in docs/matlab.md');
%! assert(tok{1}, script);

%!test
%! % The document names every function of gen_mex.py --list, with its own section.
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(['python3 -I "' gen '" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   if isempty(strfind(doc, ['### `' names{k} '`']))
%!     error('docs/matlab.md has no section for %s', names{k});
%!   end
%! end
