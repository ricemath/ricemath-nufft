function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package ricemath-nufft as a tarball.
    %
    %   tarball = build_pkg(out_dir, mex_file)
    %
    %   Copies the sources, the generated wrappers, the MEX file, the DESCRIPTION
    %   file, an INDEX file, both licence files and COPYING (a copy of the MIT file
    %   that pkg needs) into a staging folder under out_dir. It writes the file
    %   ricemath-nufft-<version>.tar.gz in out_dir and returns its path. It never
    %   writes into the source tree.
    %
    %   Copyright (c) 2026 Kevin J. Rice

    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    version = read_version(fullfile(here, 'DESCRIPTION'));
    base = ['ricemath-nufft-' version];
    stage = fullfile(out_dir, base);
    inst = fullfile(stage, 'inst');
    mkdir_checked(inst);
    mkdir_checked(fullfile(stage, 'src'));
    copy_checked(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copy_checked(fullfile(root, 'matlab', 'src', '*.c'), fullfile(stage, 'src'));
    copy_checked(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    copy_checked(mex_file, inst);
    copy_checked(fullfile(here, 'DESCRIPTION'), stage);
    copy_checked(fullfile(root, 'LICENSE-MIT'), stage);
    copy_checked(fullfile(root, 'LICENSE-APACHE'), stage);
    copy_checked(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(fullfile(stage, 'INDEX'), root);
    tar_file = fullfile(out_dir, [base '.tar']);
    tar(tar_file, base, out_dir);
    gzip(tar_file, out_dir);
    delete(tar_file);
    tarball = fullfile(out_dir, [base '.tar.gz']);
end

function version = read_version(description)
    text = fileread(description);
    tok = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once');
    if isempty(tok)
        error('build_pkg:description', 'no Version in %s', description);
    end
    version = tok{1};
end

function mkdir_checked(folder)
    [ok, msg] = mkdir(folder);
    if ~ok
        error('build_pkg:mkdir', 'cannot make %s: %s', folder, msg);
    end
end

function copy_checked(from, to)
    [ok, msg] = copyfile(from, to);
    if ~ok
        error('build_pkg:copy', 'cannot copy %s: %s', from, msg);
    end
end

function write_index(index_file, root)
    gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, out] = system(['python3 -I "' gen '" --list']);
    if status ~= 0
        error('build_pkg:list', 'gen_mex.py --list failed: %s', out);
    end
    names = strsplit(strtrim(out), "\n");
    fid = fopen(index_file, 'w');
    if fid < 0
        error('build_pkg:index', 'cannot write %s', index_file);
    end
    fprintf(fid, 'ricemath-nufft >> Non-uniform fast Fourier transform\n');
    fprintf(fid, 'Functions\n');
    fprintf(fid, ' ricemath.nufft.%s\n', names{:});
    fclose(fid);
end
