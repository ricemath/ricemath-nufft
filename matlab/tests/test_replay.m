function test_replay()
    % TEST_REPLAY Replay every row of the fixture results file through the wrappers.
    %
    %   The file name is in the environment variable RICEMATH_NUFFT_RESULTS. The
    %   test compares the status, the result bits (NaN by bits) and the detail
    %   field of each R line with the result of the public wrappers.
    %
    %   Copyright (c) 2026 Kevin J. Rice

end

%!function lines = replay_load()
%! % REPLAY_LOAD Read the results file named by RICEMATH_NUFFT_RESULTS.
%! path = getenv('RICEMATH_NUFFT_RESULTS');
%! if isempty(path)
%!   error('replay:unset', 'RICEMATH_NUFFT_RESULTS is not set');
%! end
%! text = fileread(path);
%! lines = strsplit(strtrim(text), "\n");
%! if numel(lines) < 2 || ~strncmp(lines{end}, 'END', 3)
%!   error('replay:file', 'RICEMATH_NUFFT_RESULTS has no END line: %s', path);
%! end
%!endfunction

%!function [bits, status, detail] = replay_run(fname, argtext)
%! % REPLAY_RUN Run one fixture row through the wrappers.
%! args = replay_args(argtext);
%! status = 0;
%! detail = '-';
%! tol = 1e-12;
%! switch fname
%!   case 'polar'
%!     a = cell2mat(args);
%!     v = struct('re', a(3), 'im', a(4), 'covariance', a(5));
%!     [o, err] = ricemath.nufft.polar(a(1) + 1i * a(2), v);
%!     res = [o.amplitude, o.amplitude_std_dev, o.phase, o.phase_std_dev];
%!   case 'type1_1d_u'
%!     [o, var, err] = ricemath.nufft.nudft1_direct_u(args{2}(:), cplx(args{3}), cplx(args{4}), ...
%!                                                    args{5}(:), 1, args{1});
%!     if isempty(err)
%!       trip = [var.re(:), var.im(:), var.covariance(:)].';
%!       res = [flat(o), trip(:).'];
%!     end
%!   otherwise
%!     d = sscanf(fname, 'type%*d_%dd');
%!     kind = sscanf(fname, 'type%d');
%!     sflag = double(args{1} > 0);
%!     pts = reshape(args{3}, d, []).';
%!     switch kind
%!       case 1
%!         if d == 1
%!           [o, err] = ricemath.nufft.nufft1(pts, cplx(args{4}), sflag, tol, args{2});
%!         else
%!           fn = str2func(sprintf('ricemath.nufft.nufft1_%dd', d));
%!           [o, err] = fn(pts, cplx(args{4}), args{2}(:).', sflag, tol);
%!         end
%!       case 2
%!         if d == 1
%!           [o, err] = ricemath.nufft.nufft2(pts, cplx(args{4}), sflag, tol);
%!         else
%!           fn = str2func(sprintf('ricemath.nufft.nufft2_%dd', d));
%!           [o, err] = fn(pts, cplx(args{4}), args{2}(:).', sflag, tol);
%!         end
%!       otherwise
%!         fn = str2func(sprintf('ricemath.nufft.nufft3_%dd', d));
%!         [o, err] = fn(pts, cplx(args{4}), reshape(args{2}, d, []).', sflag, tol);
%!     end
%!     if isempty(err)
%!       res = flat(o);
%!     end
%! end
%! if ~isempty(err)
%!   status = err.status;
%!   detail = err.name;
%!   res = [];
%! end
%! bits = bits_text(res);
%!endfunction

%!function z = cplx(v)
%! % CPLX Interleaved real numbers to a complex column.
%! z = v(1:2:end).' + 1i * v(2:2:end).';
%!endfunction

%!function v = flat(o)
%! % FLAT A complex column to interleaved real numbers.
%! o = o(:);
%! v = reshape([real(o).'; imag(o).'], 1, []);
%!endfunction

%!function text = bits_text(v)
%! % BITS_TEXT The IEEE 754 bits of each value as 16 hexadecimal digits.
%! if isempty(v)
%!   text = '-';
%!   return
%! end
%! b = typecast(double(v(:).'), 'uint64');
%! parts = cell(1, numel(b));
%! for k = 1:numel(b)
%!   parts{k} = lower(dec2hex(b(k), 16));
%! end
%! text = strjoin(parts, ',');
%!endfunction

%!function args = replay_args(text)
%! % REPLAY_ARGS Decode the argument list of an R line into numeric vectors.
%! items = strsplit(text, ',');
%! args = {};
%! k = 1;
%! while k <= numel(items)
%!   item = items{k};
%!   if item(1) == 'n'
%!     n = str2double(item(2:end));
%!     vals = zeros(1, n);
%!     for j = 1:n
%!       vals(j) = decode(items{k + j});
%!     end
%!     args{end + 1} = vals; %#ok<AGROW>
%!     k = k + n + 1;
%!   else
%!     args{end + 1} = decode(item); %#ok<AGROW>
%!     k = k + 1;
%!   end
%! end
%!endfunction

%!function v = decode(item)
%! % DECODE One integer (i and digits) or one double (16 hexadecimal digits).
%! if item(1) == 'i'
%!   v = str2double(item(2:end));
%! else
%!   hi = uint64(hex2dec(item(1:8)));
%!   lo = uint64(hex2dec(item(9:16)));
%!   v = typecast(hi * uint64(4294967296) + lo, 'double');
%! end
%!endfunction

%!test
%! % RICEMATH_NUFFT_RESULTS unset: the replay fails with a message naming it.
%! old = getenv('RICEMATH_NUFFT_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_NUFFT_RESULTS', '');
%!   try
%!     replay_load();
%!     error('no error thrown');
%!   catch e
%!     assert(~isempty(strfind(e.message, 'RICEMATH_NUFFT_RESULTS')));
%!   end_try_catch
%! unwind_protect_cleanup
%!   setenv('RICEMATH_NUFFT_RESULTS', old);
%! end_unwind_protect

%!test
%! % Every R line has the same status, bits and detail as the Rust core.
%! lines = replay_load();
%! t0 = tic();
%! diffs = {};
%! count = 0;
%! seen = {};
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!   if ~strcmp(f{1}, 'R')
%!     continue
%!   end
%!   count = count + 1;
%!   fname = strtok(f{4}, ':');
%!   seen{end + 1} = fname; %#ok<AGROW>
%!   [bits, status, detail] = replay_run(fname, f{5});
%!   if status ~= str2double(f{7}) || ~strcmp(detail, f{8}) || ~strcmp(bits, f{6})
%!     diffs{end + 1} = sprintf('line %d, %s', k, f{4}); %#ok<AGROW>
%!   end
%! end
%! last = strsplit(strtrim(lines{end}));
%! printf('replayed %d lines, %d differences, %.1f s\n', count, numel(diffs), toc(t0));
%! for k = 1:min(10, numel(diffs))
%!   printf('difference: %s\n', diffs{k});
%! end
%! assert(strcmp(last{1}, 'END'));
%! assert(count, str2double(last{2}));
%! assert(numel(diffs), 0);
%! wanted = {'polar', 'type1_1d', 'type1_1d_u', 'type1_2d', 'type1_3d', 'type2_1d', ...
%!           'type2_2d', 'type2_3d', 'type3_1d', 'type3_2d', 'type3_3d'};
%! assert(all(ismember(wanted, seen)));
