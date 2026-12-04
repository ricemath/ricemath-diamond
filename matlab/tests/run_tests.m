function failures = run_tests()
%RUN_TESTS  Run the %! blocks of every test_*.m file next to this file.
%   failures = run_tests()
%
%   Outputs:
%     failures  number of failed blocks; a file with no block counts as one failure (count)
%
%   Errors: none; a failure is counted and printed.
%
%   Copyright (c) 2026 Kevin J. Rice

here = fileparts(mfilename('fullpath'));
files = dir(fullfile(here, 'test_*.m'));
failures = 0;
for k = 1:numel(files)
    [~, name] = fileparts(files(k).name);
    [passed, total] = test(name, 'quiet');
    failures = failures + max(total - passed, 1 - total);
    printf('%s: %d of %d passed\n', name, passed, total);
end
printf('%d failures\n', failures);
end
