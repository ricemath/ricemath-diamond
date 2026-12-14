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

function test_examples(document)
    % TEST_EXAMPLES  Run each page example and compare its printed result.
    %   Each example is a matlab block followed by "Printed result:" and a text block.
    %   Errors: ricemath:docs:mismatch names the first changed line.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    pattern = '```matlab\n([^`]*)```\s*Printed result:\s*```text\n([^`]*)```';
    blocks = regexp(document, pattern, 'tokens');
    assert(numel(blocks) >= 38, 'too few examples on the page');
    for k = 1:numel(blocks)
        compare_lines(blocks{k}{2}, evalc(blocks{k}{1}), sprintf('page example %d', k));
    end
end

function compare_lines(expected, actual, label)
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
%! % Given each function section, running its example prints the result shown on the page.
%! test_examples();
%!test
%! % Given one changed example result, the check must name the example.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! document = strrep(document, 'Printed result:', 'Printed result:', 'once');
%! start = strfind(document, 'Printed result:');
%! tail = regexprep(document(start(1):end), '(```text\n)[^\n]*', '$1changed', 'once');
%! caught = false;
%! try
%!   test_examples([document(1:start(1) - 1) tail]);
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:docs:mismatch');
%! end
%! assert(caught);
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
