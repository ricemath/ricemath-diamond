function out = depolarizing_discrimination(prior, d, p, q)
%DEPOLARIZING_DISCRIMINATION  Call rm_diamond_depolarizing_discrimination of the C library, with broadcast.
%   out = ricemath.diamond.depolarizing_discrimination(prior, d, p, q)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     prior  prior probability of channel 1 (dimensionless)
%     d  system dimension, integer count (dimensionless)
%     p  parameter of channel 1 (dimensionless)
%     q  parameter of channel 2 (dimensionless)
%
%   Outputs:
%     out  result, same shape as the inputs; version: character vector
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the field and the reason of the C error detail.
%
%   Copyright (c) 2026 Kevin J. Rice

out = ricemath_diamond_call('depolarizing_discrimination', prior, d, p, q);
end
