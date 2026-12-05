function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage an Octave binary package outside the checkout.
    %   archive = build_pkg(out_dir, mex_file)
    %   Inputs: out_dir is an external output folder; mex_file is the built gateway.
    %   Output: archive is the full path to ricemath-diamond-<version>.tar.gz.
    %   Errors: ricemath:pkg:invalid_path for an output path inside the checkout.
    %   Other I/O or generator failures raise an assertion.
    %   Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = external_path(out_dir, root);
    assert(isfile(mex_file), 'MEX file does not exist');
    mex_file = canonicalize_file_name(mex_file);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '^Version: ([^\r\n]+)$', 'tokens', 'once', 'lineanchors');
    toml = fileread(fullfile(root, 'Cargo.toml'));
    core = regexp(toml, '^version = "([^"]+)"', 'tokens', 'once', 'lineanchors');
    assert(strcmp(version{1}, core{1}), 'package version differs from Cargo.toml');
    assert(mkdir(out_dir));
    stage = tempname(out_dir);
    assert(mkdir(stage));
    remove_stage = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-diamond-' version{1}];
    folder = fullfile(stage, name);
    inst = fullfile(folder, 'inst');
    assert(mkdir(inst));
    assert(copyfile(fullfile(root, 'matlab', 'src', '*'), inst));
    assert(copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), inst));
    assert(copyfile(mex_file, fullfile(inst, ['ricemath_diamond_mex.' mexext()])));
    assert(copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), folder));
    assert(copyfile(fullfile(root, 'LICENSE-MIT'), folder));
    assert(copyfile(fullfile(root, 'LICENSE-APACHE'), folder));
    assert(copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(folder, 'COPYING')));
    write_index(root, folder);
    archive = fullfile(out_dir, [name '.tar.gz']);
    command = ['tar -czf ' shell_quote(archive) ' -C ' shell_quote(stage) ...
               ' ' shell_quote(name)];
    [status, output] = system(command);
    assert(status == 0, 'cannot create package archive: %s', output);
end

function target = external_path(target, root)
    % EXTERNAL_PATH  Resolve existing ancestors, including symbolic links, before writing.
    target = make_absolute_filename(target);
    ancestor = target;
    suffix = {};
    while ~isfolder(ancestor)
        [parent, leaf, extension] = fileparts(ancestor);
        assert(~strcmp(parent, ancestor), 'output has no existing parent');
        suffix = [{[leaf extension]} suffix];
        ancestor = parent;
    end
    target = fullfile(canonicalize_file_name(ancestor), suffix{:});
    root = canonicalize_file_name(root);
    if strcmp(target, root) || strncmp(target, [root filesep()], numel(root) + 1)
        error('ricemath:pkg:invalid_path', 'output folder must be outside the checkout');
    end
end

function write_index(root, folder)
    % WRITE_INDEX  List every generated public wrapper in the package index.
    old_dir = pwd();
    restore = onCleanup(@() cd(old_dir));
    cd(root);
    [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(text), sprintf('\n'));
    fid = fopen(fullfile(folder, 'INDEX'), 'w');
    assert(fid >= 0, 'cannot write INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-diamond >> Quantum channel distances and bounds\n');
    fprintf(fid, 'Quantum information\n');
    for k = 1:numel(names)
        fprintf(fid, '  ricemath.diamond.%s\n', names{k});
    end
end

function quoted = shell_quote(value)
    % SHELL_QUOTE  Keep paths, spaces and apostrophes literal in the tar invocation.
    quote = char(39);
    quoted = [quote strrep(value, quote, char([39 34 39 34 39])) quote];
end
