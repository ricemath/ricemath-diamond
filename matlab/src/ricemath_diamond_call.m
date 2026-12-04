function out = ricemath_diamond_call(name, varargin)
%RICEMATH_DIAMOND_CALL  Call one function of the C library through the MEX gateway.
%   out = ricemath_diamond_call(name, arg1, ...)
%
%   Inputs:
%     name  character vector, a function name of the gateway or 'version' (no unit)
%     arg   real numeric arrays (dimensionless); integer and logical classes become double,
%           single stays single and selects the _f32 export
%
%   Outputs:
%     out  array of the common input shape, or the version text
%
%   Errors: ricemath:diamond:invalid_input for an argument that is not a real numeric array;
%   the other identifiers come from the gateway, one per C error kind.
%
%   Copyright (c) 2026 Kevin J. Rice

args = varargin;
for k = 1:numel(args)
    a = args{k};
    if ~(isnumeric(a) || islogical(a)) || ~isreal(a)
        error('ricemath:diamond:invalid_input', 'argument %d must be a real numeric array', k);
    end
    if ~isa(a, 'single')
        args{k} = double(a);
    end
end
out = ricemath_diamond_mex(name, args{:});
end
