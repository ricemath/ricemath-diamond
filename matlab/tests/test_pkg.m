function test_pkg()
    % TEST_PKG  Build, install and call the package without checkout paths.
    %   Given a built MEX, installation uses only a temporary prefix and list.
    %   Errors: assertions fail on source-tree writes or a checkout-loaded function.
    %   Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    original_path = path();
    restore_path = onCleanup(@() path(original_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    work = tempname();
    mkdir(work);
    remove_work = onCleanup(@() rmdir(work, 's'));
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    restore_pkg = onCleanup(@() restore_settings(prefix, archprefix, local_list, global_list));
    pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'local.list'));
    pkg('global_list', fullfile(work, 'global.list'));
    mex_file = which('ricemath_diamond_mex');
    before = tree_snapshot(root);
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(isfile(archive));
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
    assert(before, tree_snapshot(root));
    pkg('unload', 'ricemath-diamond');
end

function restore_settings(prefix, archprefix, local_list, global_list)
    % RESTORE_SETTINGS  Restore the caller's package database locations.
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    pkg('global_list', global_list);
end

function result = tree_snapshot(root)
    % TREE_SNAPSHOT  Capture names, sizes and modification times of binding source files.
    files = dir(fullfile(root, 'matlab'));
    result = '';
    for k = 1:numel(files)
        if any(strcmp(files(k).name, {'.', '..'}))
            continue
        end
        name = fullfile(root, 'matlab', files(k).name);
        result = [result sprintf('%s %d %.12g\n', name, files(k).bytes, files(k).datenum)];
        if files(k).isdir
            result = [result tree_snapshot_folder(name)];
        end
    end
end

function result = tree_snapshot_folder(folder)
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
            result = [result tree_snapshot_folder(name)];
        end
    end
end

%!test
%! test_pkg();
