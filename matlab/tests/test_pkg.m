function test_pkg(isolated)
    % TEST_PKG  Build, install and call the package without checkout paths.
    %   Given a built MEX, installation uses only a temporary prefix and list.
    %   Errors: assertions fail on source-tree writes or a checkout-loaded function.
    %   Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        command = sprintf(['octave --no-gui --no-window-system --norc --quiet ' ...
                           '--eval "addpath(''%s''); test_pkg(true);"'], ...
                          fullfile(root, 'matlab', 'tests'));
        [status, output] = system(command);
        assert(status == 0, 'package subprocess failed: %s', output);
        return
    end
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    addpath(fullfile(root, 'matlab', 'pkg'));
    work = tempname();
    mkdir(work);
    remove_work = onCleanup(@() rmdir(work, 's'));
    pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'local.list'));
    pkg('global_list', fullfile(work, 'global.list'));
    mex_file = which('ricemath_diamond_mex');
    before = tree_snapshot(fullfile(root, 'matlab'));
    rejected = false;
    try
        build_pkg(fullfile(root, 'matlab', 'forbidden-output'), mex_file);
    catch err
        rejected = strcmp(err.identifier, 'ricemath:pkg:invalid_path');
    end
    assert(rejected, 'builder must reject an output folder inside the checkout');
    archive = build_pkg(fullfile(work, 'build output''s'), mex_file);
    assert(isfile(archive));
    stages = dir(fullfile(work, 'build output''s'));
    assert(numel(stages), 3);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_diamond_mex ricemath_diamond_call;
    pkg('install', '-local', archive);
    uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-diamond'));
    pkg('load', 'ricemath-diamond');
    assert(strncmp(which('ricemath_diamond_mex'), work, numel(work)));
    assert(strncmp(which('ricemath.diamond.depolarizing_diamond'), work, numel(work)));
    value = ricemath.diamond.depolarizing_diamond(2, 0.1, 0.3);
    assert(abs(value - 0.3) < 1e-14);
    assert(before, tree_snapshot(fullfile(root, 'matlab')));
    pkg('unload', 'ricemath-diamond');
end

function result = tree_snapshot(folder)
    % TREE_SNAPSHOT_FOLDER  Recurse through a source subfolder without shell commands.
    files = dir(folder);
    result = '';
    for k = 1:numel(files)
        if any(strcmp(files(k).name, {'.', '..'}))
            continue
        end
        name = fullfile(folder, files(k).name);
        result = [result sprintf('%s %d %.12g\n', name, files(k).bytes, files(k).datenum)];
        if files(k).isdir
            result = [result tree_snapshot(name)];
        end
    end
end

%!test
%! test_pkg();
