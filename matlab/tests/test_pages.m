function test_pages()
    % TEST_PAGES  Run each octave example block of docs/matlab.md and compare its output.
    %   Errors: ricemath:pages:mismatch names the function whose output differs.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    blocks = regexp(document, '```octave\n([\s\S]*?)```\s*```text\n([\s\S]*?)```', 'tokens');
    assert(numel(blocks) >= 38, 'too few example blocks');
    for k = 1:numel(blocks)
        actual = evalc(blocks{k}{1});
        if ~strcmp(strtrim(actual), strtrim(blocks{k}{2}))
            error('ricemath:pages:mismatch', 'example block %d differs', k);
        end
    end
    names = regexp(document, '^### `(\w+)`$', 'tokens', 'lineanchors');
    assert(numel(names) == 37, 'each function needs its own section');
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['**Call:** `ricemath.diamond.' names{k}{1} '('])));
    end
end

%!test
%! % Given the page, when each example block runs, then its output equals the block after it.
%! test_pages();
