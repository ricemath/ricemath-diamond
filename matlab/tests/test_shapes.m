function test_shapes()
    % TEST_SHAPES  Replay Rust bits and reject bad slice lengths for every new wrapper.
    %   Expected bits come from one Rust run, RICEMATH_DIAMOND_RESULTS, made by the gate.
    %   Complex vectors use row-major entries interleaved as real, imaginary parts.
    %   Errors: none.
    %
    %   Copyright (c) 2026 Kevin J. Rice

    test('test_shapes');
end

%!function [name, args, slice] = unpack(id, a)
%!  a = a(:)';
%!  names = {'pauli_diagonal_diamond', 'pauli_channel_diamond', 'qubit_ptm_diamond', ...
%!    '', 'unitary_diamond_from_phases', 'unitary_diamond_qubit', ...
%!    'unitary_discrimination_from_phases', 'unitary_discrimination_qubit', ...
%!    'hermitian_eigenvalues', 'hermitian_eigen', 'psd_sqrt', 'trace_norm', ...
%!    'operator_norm', 'helstrom_success', 'choi_from_kraus', 'choi_of_unitary', ...
%!    'choi_output_trace', 'diamond_bounds', 'diamond_distance_bounds', ...
%!    'diamond_lower_at', 'diamond_lower_product', 'pauli_twirl', 'average_gate_fidelity', ...
%!    'schatten_norm', 'state_fidelity', 'weyl_channel_diamond', '', 'weyl_channel_choi', ...
%!    'pauli_transfer_matrix', 'process_fidelity', 'unitarity', ...
%!    'unitary_diamond_copies_from_phases', 'unitary_discrimination_copies_from_phases', ...
%!    'copies_for_perfect_discrimination', 'pauli_channel_discrimination', '', ...
%!    'qubit_ptm_discrimination'};
%!  name = names{id + 1};
%!  scalars = [1 1 0 0 0 0 1 1 1 1 1 1 1 2 2 1 2 2 2 2 2 1 1 2 1 1 0 1 1 1 1 1 2 0 2 0 1];
%!  ns = scalars(id + 1);
%!  args = num2cell(a(1:ns));
%!  rest = a(ns + 1:end);
%!  pairs = [1 2 5 7 13 18 19 20 24 25 34 36];
%!  complex_pairs = [5 7 13 18 19 20 24];
%!  slice = ns + 1;
%!  if ismember(id, pairs)
%!    count = rest(1) * (1 + ismember(id, complex_pairs));
%!    args = [args, {rest(2:count + 1), rest(count + 2:end)}];
%!  else
%!    args = [args, {rest}];
%!  end
%!  if id == 23
%!    args = args([1 3 2]);
%!    slice = 2;
%!  elseif id == 31
%!    args = args([2 1]);
%!    slice = 1;
%!  elseif id == 32
%!    args = args([1 3 2]);
%!    slice = 2;
%!  end
%!endfunction
%!test
%! lines = strsplit(fileread(getenv('RICEMATH_DIAMOND_RESULTS')), "\n");
%! seen = zeros(2, 37);
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if numel(f) < 7 || ~strcmp(f{1}, 'R') || str2double(f{7}) ~= 0
%!     continue;
%!   end
%!   id = str2double(f{3});
%!   if ismember(id, [3 26 35])
%!     continue;
%!   end
%!   [name, args, slice] = unpack(id, hex2num(strsplit(f{5}, ','))');
%!   want = hex2num(strsplit(f{6}, ','));
%!   precision = 1 + strcmp(f{2}, 'f32');
%!   if precision == 2
%!     args = cellfun(@single, args, 'UniformOutput', false);
%!     want = single(want);
%!   end
%!   got = feval(['ricemath.diamond.' name], args{:});
%!   assert(class(got), class(want));
%!   assert(size(got), [numel(want), 1]);
%!   assert(typecast(got(:), 'uint8'), typecast(want(:), 'uint8'));
%!   if seen(precision, id + 1) == 0 && ~isempty(args{slice})
%!     bad = args;
%!     bad{slice} = zeros(1, 513, class(bad{slice}));
%!     try
%!       feval(['ricemath.diamond.' name], bad{:});
%!       assert(false, 'bad length accepted');
%!     catch err
%!       assert(err.identifier, 'ricemath:diamond:invalid_input');
%!     end
%!   end
%!   seen(precision, id + 1) += 1;
%! end
%! seen(:, [4 27 36]) = 1;
%! assert(all(seen(:) > 0));
%!test
%! try
%!   ricemath.diamond.choi_from_kraus(1, 1, []);
%!   assert(false, 'empty Kraus list accepted');
%! catch err
%!   assert(err.identifier, 'ricemath:diamond:invalid_input');
%!   assert(~isempty(strfind(err.message, 'kraus:')));
%! end
%! a = [1 0 0 0 0 0 2 0];
%! row = ricemath.diamond.hermitian_eigen(2, a);
%! col = ricemath.diamond.hermitian_eigen(2, a');
%! assert(typecast(row, 'uint8'), typecast(col, 'uint8'));
%! assert(class(ricemath.diamond.trace_norm(2, single(a))), 'single');
%! invalid = {{2, a(1:end - 1)}, {2, reshape(a, 2, 4)}, ...
%!   {2, sparse(a)}, {2, complex(a, ones(size(a)))}, {2, ones(2, 2, 2)}, ...
%!   {NaN, a}, {Inf, a}, {-1, a}, {1.5, a}, {[2 2], a}};
%! for k = 1:numel(invalid)
%!   try
%!     ricemath.diamond.trace_norm(invalid{k}{:});
%!     assert(false, 'bad shape accepted');
%!   catch err
%!     assert(err.identifier, 'ricemath:diamond:invalid_input');
%!   end
%! end
