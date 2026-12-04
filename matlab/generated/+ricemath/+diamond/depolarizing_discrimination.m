function out = depolarizing_discrimination(prior, d, p, q)
%DEPOLARIZING_DISCRIMINATION  Call rm_diamond_depolarizing_discrimination of the C library, with broadcast.
%   out = ricemath.diamond.depolarizing_discrimination(prior, d, p, q)
%
%   Inputs (real arrays; a scalar is broadcast; a single input gives a single result):
%     prior  prior probability of the first channel (dimensionless)
%     d  system dimension, integer count (dimensionless)
%     p  parameter of the first channel (dimensionless)
%     q  parameter of the second channel (dimensionless)
%
%   Outputs:
%     out  result of the C function, same shape as the inputs (dimensionless)
%
%   Errors: ricemath:diamond:invalid_input, ricemath:diamond:no_value,
%   ricemath:diamond:null_pointer, ricemath:diamond:panic,
%   ricemath:diamond:unknown_error; the message has the field and the reason of the
%   C error detail.
%
%   Copyright (c) 2026 Kevin J. Rice

out = ricemath_diamond_call('depolarizing_discrimination', prior, d, p, q);
end
