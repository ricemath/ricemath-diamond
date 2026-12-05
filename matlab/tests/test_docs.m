function test_docs(document)
    % TEST_DOCS  Check the documented script, output and complete public API.
    %   test_docs(document) checks supplied Markdown; no argument reads docs/matlab.md.
    %   Errors: ricemath:docs:mismatch names the first changed line.
    %   Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    code = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(code), 'missing MATLAB example block');
    compare_lines(code{1}, fileread(script), 'script');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    output = regexp(document, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(output), 'missing expected output block');
    actual = evalc(fileread(script));
    compare_lines(output{1}, actual, 'output');
    old_dir = pwd();
    restore = onCleanup(@() cd(old_dir));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(names), sprintf('\n'));
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.diamond.' names{k} '('])), ...
               ['undocumented function: ' names{k}]);
    end
end

function compare_lines(expected, actual, label)
    % COMPARE_LINES  Report an exact mismatch with its block and line number.
    expected = strsplit(expected, sprintf('\n'), 'CollapseDelimiters', false);
    actual = strsplit(actual, sprintf('\n'), 'CollapseDelimiters', false);
    for k = 1:max(numel(expected), numel(actual))
        if k > numel(expected) || k > numel(actual) || ~strcmp(expected{k}, actual{k})
            error('ricemath:docs:mismatch', '%s line %d differs', label, k);
        end
    end
end

%!test
%! % Given the guide, running the example proves its code, output and API coverage.
%! test_docs();
%!test
%! % Given one changed output line, validation must name that line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! tail = document(start:end);
%! tail = regexprep(tail, '(```text\n)[^\n]*', '$1changed output', 'once');
%! document = [document(1:start - 1) tail];
%! caught = false;
%! try
%!   test_docs(document);
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:docs:mismatch');
%!   assert(err.message, 'output line 1 differs');
%! end
%! assert(caught);
