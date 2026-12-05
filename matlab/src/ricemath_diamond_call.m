function out = ricemath_diamond_call(name, varargin)
    % RICEMATH_DIAMOND_CALL  Call one function of the C library through the MEX gateway.
    %   out = ricemath_diamond_call(name, arg1, ...)
    %
    %   Inputs: name is a gateway function name or 'version'; each arg is a real numeric array
    %   (dimensionless); integers and logicals become double, single selects the _f32 export.
    %   Slices are real vectors, complex entries interleaved re, im in row-major order.
    %   Slice functions take scalar parameters and return a column vector of results.
    %   Outputs: out is that column, the common scalar input shape, or the version text.
    %   Errors: ricemath:diamond:invalid_input for a bad argument; the gateway throws the others.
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
    out = ricemath_diamond_mex(name, args{:});
end
