function test_part1()
%TEST_PART1  Tests of part 1: the gateway, the generated wrappers and the Rust bits.
%   test_part1()
%
%   The blocks below run under test('test_part1'); run_tests() does that. Expected bits come
%   from one Rust run: the file named by RICEMATH_DIAMOND_RESULTS, written by the example
%   fixture_results (the rows have the arguments and the result as hex of the f64 bits).
%
%   Errors: a failed block is reported by test().
%
%   Copyright (c) 2026 Kevin J. Rice

test('test_part1');
end

%!function check_rows(id, name)
%!  lines = strsplit(fileread(getenv('RICEMATH_DIAMOND_RESULTS')), "\n");
%!  seen = struct('f64', 0, 'f32', 0);
%!  compared = 0;
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) < 7 || ~strcmp(f{1}, 'R') || str2double(f{3}) ~= id || str2double(f{7}) ~= 0
%!      continue;
%!    end
%!    if seen.(f{2}) >= 2
%!      continue;
%!    end
%!    seen.(f{2}) += 1;
%!    args = num2cell(hex2num(strsplit(f{5}, ',')));
%!    want = hex2num(f{6});
%!    if strcmp(f{2}, 'f32')
%!      args = cellfun(@single, args, 'UniformOutput', false);
%!      want = single(want);
%!    end
%!    got = eval(sprintf('ricemath.diamond.%s(args{:})', name));
%!    assert(class(got), class(want));
%!    assert(typecast(got, 'uint8'), typecast(want, 'uint8'));
%!    compared += 1;
%!  end
%!  assert(compared > 0);
%!endfunction

%!test
%! check_rows(3, 'depolarizing_diamond');

%!test
%! check_rows(26, 'dephasing_diamond');

%!test
%! check_rows(35, 'depolarizing_discrimination');

%!test
%! r = ricemath.diamond.depolarizing_diamond(2, [0.1 0.2; 0.3 0.4], 0.5);
%! assert(size(r), [2 2]);
%! s = ricemath.diamond.depolarizing_diamond(2, 0.3, 0.5);
%! assert(typecast(r(2, 1), 'uint8'), typecast(s, 'uint8'));
%! assert(size(ricemath.diamond.depolarizing_diamond(2, 0.2 * ones(2, 3, 4), 0.5)), [2 3 4]);

%!test
%! r = ricemath.diamond.depolarizing_diamond(2, single([0.1 0.2]), 0.5);
%! assert(class(r), 'single');
%! assert(size(r), [1 2]);

%!test
%! try
%!   ricemath.diamond.depolarizing_diamond(1000, 0.1, 0.2);
%!   assert(false, 'no error');
%! catch err
%!   assert(err.identifier, 'ricemath:diamond:invalid_input');
%! end

%!test
%! try
%!   ricemath.diamond.depolarizing_diamond(2.5, 0.1, 0.2);
%!   assert(false, 'no error');
%! catch err
%!   assert(err.identifier, 'ricemath:diamond:invalid_input');
%! end

%!test
%! toml = fileread('Cargo.toml');
%! tok = regexp(toml, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.diamond.version(), tok{1});

%!test
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(isfile(fullfile('matlab', 'generated', '+ricemath', '+diamond', [names{k} '.m'])));
%! end
%! assert(sort(ricemath_diamond_mex('functions')), sort(names(:)));
