function test_replay()
    % TEST_REPLAY  Replay every native R line through the public MATLAB wrappers.
    %   Given RICEMATH_DIAMOND_RESULTS, compare status, binary64 bits and detail field.
    %   Errors: missing results, incomplete coverage or any difference fails the test.
    %   Copyright (c) 2026 Kevin J. Rice

    path = getenv('RICEMATH_DIAMOND_RESULTS');
    assert(~isempty(path), 'RICEMATH_DIAMOND_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), "\n");
    header = fileread(fullfile(fileparts(mfilename('fullpath')), ...
                               '..', '..', 'capi', 'include', 'ricemath_diamond.h'));
    seen = zeros(2, 37);
    differences = {};
    count = 0;
    for k = 1:numel(lines) - 1
        f = strsplit(lines{k}, "\t");
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'invalid R line %d', k);
        id = str2double(f{3});
        [name, args] = unpack(id, numbers(f{5}));
        precision = 1 + strcmp(f{2}, 'f32');
        if precision == 2
            args = cellfun(@single, args, 'UniformOutput', false);
        end
        seen(precision, id + 1) = seen(precision, id + 1) + 1;
        count = count + 1;
        try
            [got, err] = feval(['ricemath.diamond.' name], args{:});
            check_row(f, got, err, name, args, header);
        catch failure
            differences{end + 1} = sprintf('line %d %s: %s', k, name, failure.message);
        end
    end
    ending = sscanf(lines{end}, 'END %d');
    assert(isscalar(ending) && ending == count, 'R count does not equal END');
    assert(numel(ricemath_diamond_mex('functions')), size(seen, 2));
    assert(all(seen(:) > 0), 'every bound function must have f64 and f32 rows');
    fprintf('MATLAB replay: %d rows, %d differences\n', count, numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(isempty(differences), 'fixture replay differs from the Rust core');
end

function values = numbers(text)
    % Decode the empty-list marker before interpreting any hexadecimal numbers.
    values = [];
    if ~strcmp(text, '-')
        values = hex2num(strsplit(text, ','));
    end
end

function check_row(f, got, err, name, args, header)
    % Check errors in both output forms; successful f32 results widen exactly to f64.
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        assert(err.code, status);
        kinds = {'ok', 'invalid_input', 'no_value', 'null_pointer', 'panic', 'unknown_error'};
        assert(err.kind_name, kinds{mod(str2double(f{7}), 256) + 1});
        assert(err.set, 0);
        assert(ischar(err.reason) && ~isempty(err.reason));
        numeric = {'expected', 'found', 'index', 'expected_value', 'found_value'};
        assert(~any(isfield(err, numeric)), 'unset detail fields must be absent');
        if ~isempty(err.field)
            field = err.field;
        end
        assert(isempty(got));
        caught = false;
        try
            feval(['ricemath.diamond.' name], args{:});
        catch thrown
            caught = true;
            assert(thrown.identifier, ['ricemath:diamond:' err.kind_name]);
            assert(~isempty(strfind(thrown.message, err.message)));
        end
        assert(caught, 'one-output call did not throw');
    end
    assert(field, f{8});
    want = numbers(f{6});
    if isempty(err)
        precision = 'double';
        if strcmp(f{2}, 'f32')
            precision = 'single';
        end
        assert(class(got), precision);
    end
    assert(typecast(double(got(:)), 'uint64'), typecast(want(:), 'uint64'));
    assert(status, c_status(str2double(f{7}), f{8}, name, header));
end

function status = c_status(reference, field, name, header)
    % Reference positions belong to the numbered API; encode the same field in the C ABI.
    declaration = regexp(header, ['int32_t rm_diamond_' name '\(([^;]+)\);'], 'tokens', 'once');
    assert(~isempty(declaration), 'missing C declaration for %s', name);
    parameters = strsplit(declaration{1}, ',');
    names = cellfun(@(p) regexp(p, '\w+$', 'match', 'once'), parameters, 'UniformOutput', false);
    position = find(strcmp(names, field));
    status = mod(reference, 256);
    if ~isempty(position)
        status = status + 256 * position;
    end
end

function [name, args] = unpack(id, a)
    % Invert the numbered-call wire format, preserving wrapper argument order.
    a = a(:)';
    names = {'pauli_diagonal_diamond', 'pauli_channel_diamond', 'qubit_ptm_diamond', ...
             'depolarizing_diamond', 'unitary_diamond_from_phases', 'unitary_diamond_qubit', ...
             'unitary_discrimination_from_phases', 'unitary_discrimination_qubit', ...
             'hermitian_eigenvalues', 'hermitian_eigen', 'psd_sqrt', 'trace_norm', ...
             'operator_norm', 'helstrom_success', 'choi_from_kraus', 'choi_of_unitary', ...
             'choi_output_trace', 'diamond_bounds', 'diamond_distance_bounds', ...
             'diamond_lower_at', 'diamond_lower_product', 'pauli_twirl', ...
             'average_gate_fidelity', ...
             'schatten_norm', 'state_fidelity', 'weyl_channel_diamond', 'dephasing_diamond', ...
             'weyl_channel_choi', 'pauli_transfer_matrix', 'process_fidelity', 'unitarity', ...
             'unitary_diamond_copies_from_phases', 'unitary_discrimination_copies_from_phases', ...
             'copies_for_perfect_discrimination', 'pauli_channel_discrimination', ...
             'depolarizing_discrimination', 'qubit_ptm_discrimination'};
    name = names{id + 1};
    if ismember(id, [3 26 35])
        args = num2cell(a);
        return
    end
    scalars = [1 1 0 0 0 0 1 1 1 1 1 1 1 2 2 1 2 2 2 2 2 1 1 2 1 1 0 1 1 1 1 1 2 0 2 0 1];
    ns = scalars(id + 1);
    args = num2cell(a(1:ns));
    rest = a(ns + 1:end);
    if ismember(id, [1 2 5 7 13 18 19 20 24 25 34 36])
        count = rest(1) * (1 + ismember(id, [5 7 13 18 19 20 24]));
        args = [args, {rest(2:count + 1), rest(count + 2:end)}];
    else
        args = [args, {rest}];
    end
    if id == 23 || id == 32
        args = args([1 3 2]);
    elseif id == 31
        args = args([2 1]);
    end
end

%!test
%! test_replay();
%!test
%! saved = getenv('RICEMATH_DIAMOND_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_DIAMOND_RESULTS', '');
%!   caught = false;
%!   try
%!     test_replay();
%!   catch err
%!     caught = true;
%!     assert(~isempty(strfind(err.message, 'RICEMATH_DIAMOND_RESULTS')));
%!   end
%!   assert(caught);
%! unwind_protect_cleanup
%!   setenv('RICEMATH_DIAMOND_RESULTS', saved);
%! end_unwind_protect
