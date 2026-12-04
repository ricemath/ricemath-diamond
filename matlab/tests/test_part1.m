function test_part1()
%TEST_PART1  Tests of part 1: the gateway, the generated wrappers and the Rust bits.
%   test_part1()
%
%   Expected bits come from one Rust run: the file named by RICEMATH_DIAMOND_RESULTS, written by
%   the example fixture_results (hex of the f64 bits per row).
%
%   Errors: a failed block is reported by test().
%
%   Copyright (c) 2026 Kevin J. Rice

test('test_part1');
end

%!function check_rows(id, name)
%!  lines = strsplit(fileread(getenv('RICEMATH_DIAMOND_RESULTS')), "\n");
%!  seen = struct('f64', 0, 'f32', 0);
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) < 7 || ~strcmp(f{1}, 'R') || str2double(f{3}) ~= id || str2double(f{7}) ~= 0
%!      continue;
%!    end
%!    seen.(f{2}) += 1;
%!    args = num2cell(hex2num(strsplit(f{5}, ',')));
%!    want = hex2num(f{6});
%!    if strcmp(f{2}, 'f32')
%!      args = cellfun(@single, args, 'UniformOutput', false);
%!      want = single(want);
%!    end
%!    got = feval(['ricemath.diamond.' name], args{:});
%!    assert(class(got), class(want));
%!    assert(typecast(got, 'uint8'), typecast(want, 'uint8'));
%!  end
%!  assert(seen.f64 > 0);
%!endfunction

%!test
%! check_rows(3, 'depolarizing_diamond');
%! check_rows(26, 'dephasing_diamond');
%! check_rows(35, 'depolarizing_discrimination');

%!test
%! r = ricemath.diamond.depolarizing_diamond(2, [0.1 0.2; 0.3 0.4], 0.5);
%! s = ricemath.diamond.depolarizing_diamond(2, 0.3, 0.5);
%! assert(size(r), [2 2]);
%! assert(typecast(r(2, 1), 'uint8'), typecast(s, 'uint8'));
%! assert(size(ricemath.diamond.depolarizing_diamond(2, 0.2 * ones(2, 3, 4), 0.5)), [2 3 4]);
%! r = ricemath.diamond.depolarizing_diamond(2, single([0.1 0.2]), 0.5);
%! assert(class(r), 'single');

%!error <non-negative integer> ricemath.diamond.depolarizing_diamond(2.5, 0.1, 0.2)

%!test
%! try
%!   ricemath.diamond.depolarizing_diamond(1000, 0.1, 0.2);
%!   assert(false, 'no error');
%! catch err
%!   assert(err.identifier, 'ricemath:diamond:invalid_input');
%! end

%!test
%! toml = fileread('Cargo.toml');
%! tok = regexp(toml, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.diamond.version(), tok{1});
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! names = strsplit(strtrim(text), "\n");
%! assert(status, 0);
%! for k = 1:numel(names)
%!   assert(isfile(fullfile('matlab', 'generated', '+ricemath', '+diamond', [names{k} '.m'])));
%! end
%! assert(sort(ricemath_diamond_mex('functions')), sort(names(:)));
