function [out, err] = ricemath_diamond_call(name, varargin)
    % RICEMATH_DIAMOND_CALL  Call one function of the C library through the MEX gateway.
    %   out = ricemath_diamond_call(name, arg1, ...)
    %
    %   Inputs: name is a gateway function name or 'version'; each arg is a real numeric array
    %   (dimensionless); integers and logicals become double, single selects the _f32 export.
    %   Slices are real vectors, complex entries interleaved re, im in row-major order.
    %   Slice functions take scalar parameters and return a column vector of results.
    %   Outputs: out is that column, the common scalar input shape, or the version text.
    %   Errors: one output throws the Rust Display text; [out, err] returns the C detail.
    %
    %   Copyright (c) 2026 Kevin J. Rice

    args = varargin;
    for k = 1:numel(args)
        if ~(isnumeric(args{k}) || islogical(args{k})) || ~isreal(args{k})
            error('ricemath:diamond:invalid_input', 'argument %d must be a real numeric array', k);
        end
        if ~isa(args{k}, 'single')
            args{k} = double(args{k});
        end
    end
    [out, err] = ricemath_diamond_mex(name, args{:});
    if isempty(err)
        return;
    end
    switch err.kind_name
        case 'invalid_input'
            err.message = ['invalid input ' err.field ': ' err.reason];
        case 'no_value'
            err.message = ['no value: ' err.reason];
        otherwise
            err.message = [err.field ': ' err.reason];
    end
    if nargout < 2
        error(['ricemath:diamond:' err.kind_name], '%s', err.message);
    end
end
