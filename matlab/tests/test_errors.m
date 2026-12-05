function test_errors()
    % TEST_ERRORS  Check both public error forms and the complete C detail.
    %   Given invalid dimensions, both forms retain the core field and reason.
    %   Errors: assertions fail when an error form loses information.
    %   Copyright (c) 2026 Kevin J. Rice

    test('test_errors');
end

%!test
%! for precision = {@double, @single}
%!   args = {precision{1}(0), precision{1}(0.1), precision{1}(0.2)};
%!   [r, err] = ricemath.diamond.depolarizing_diamond(args{:});
%!   assert(isempty(r));
%!   assert(err.status, 257);
%!   assert(err.code, err.status);
%!   assert(err.kind_name, 'invalid_input');
%!   assert(err.field, 'd');
%!   assert(err.reason, 'must be in 1 ..= MAX_DIM');
%!   assert(err.set, 0);
%!   assert(err.message, ['invalid input d: ' err.reason]);
%!   assert(~isfield(err, 'expected'));
%!   assert(~isfield(err, 'found'));
%!   assert(~isfield(err, 'index'));
%!   assert(~isfield(err, 'expected_value'));
%!   assert(~isfield(err, 'found_value'));
%!   caught = false;
%!   try
%!     ricemath.diamond.depolarizing_diamond(args{:});
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, ['ricemath:diamond:' err.kind_name]);
%!     assert(~isempty(strfind(thrown.message, err.message)));
%!   end
%!   assert(caught);
%! end
%!test
%! % Given a bad second slice, the C status includes the first slice's length parameter.
%! for precision = {@double, @single}
%!   [r, err] = ricemath.diamond.qubit_ptm_diamond(precision{1}([0 0 0]), precision{1}([]));
%!   assert(isempty(r));
%!   assert(err.status, 769);
%!   assert(err.code, err.status);
%!   assert(err.kind_name, 'invalid_input');
%!   assert(err.field, 'b');
%!   assert(err.reason, 'has the wrong length');
%!   assert(err.set, 0);
%!   assert(err.message, 'invalid input b: has the wrong length');
%!   caught = false;
%!   try
%!     ricemath.diamond.qubit_ptm_diamond(precision{1}([0 0 0]), precision{1}([]));
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, 'ricemath:diamond:invalid_input');
%!     assert(~isempty(strfind(thrown.message, err.message)));
%!   end
%!   assert(caught);
%! end
%!test
%! [r, err] = ricemath.diamond.unitary_diamond_from_phases([]);
%! assert(isempty(r));
%! assert(err.field, 'phases');
%! [r, err] = ricemath.diamond.depolarizing_diamond(2, [0.1 0.2], 0.3);
%! assert(size(r), [1 2]);
%! assert(isempty(err));
%! [r, err] = ricemath.diamond.depolarizing_diamond([2 0], 0.1, 0.2);
%! assert(isempty(r));
%! assert(err.field, 'd');
%!test
%! for precision = {@double, @single}
%!   [r, err] = ricemath.diamond.copies_for_perfect_discrimination(precision{1}(0));
%!   assert(isempty(r));
%!   assert(err.status, 2);
%!   assert(err.kind_name, 'no_value');
%!   assert(err.field, '');
%!   assert(err.set, 0);
%!   assert(err.message, ['no value: ' err.reason]);
%!   caught = false;
%!   try
%!     ricemath.diamond.copies_for_perfect_discrimination(precision{1}(0));
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, 'ricemath:diamond:no_value');
%!     assert(~isempty(strfind(thrown.message, err.message)));
%!   end
%!   assert(caught);
%! end
