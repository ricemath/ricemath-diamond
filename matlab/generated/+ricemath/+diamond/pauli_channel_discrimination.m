function out = pauli_channel_discrimination(prior, n, p, q)
%PAULI_CHANNEL_DISCRIMINATION  Call rm_diamond_pauli_channel_discrimination of the C library, with broadcast.
%   out = ricemath.diamond.pauli_channel_discrimination(prior, n, p, q)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     prior  prior probability of channel 1 (dimensionless)
%     n  real value (dimensionless); integer
%     p  parameter of channel 1 (dimensionless)
%     q  parameter of channel 2 (dimensionless)
%   Slices are real vectors; complex entries are interleaved re, im, row-major.
%   Scalars do not broadcast for slice functions. Buffers return column vectors.
%   Bounds: lower, upper. Eigen: values, then interleaved column eigenvectors
%   stored row-major. Empty vectors follow the core input rules.
%
%   Outputs:
%     out  result, same shape as the inputs; version: character vector
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the field and the reason of the C error detail.
%
%   Copyright (c) 2026 Kevin J. Rice

out = ricemath_diamond_call('pauli_channel_discrimination', prior, n, p, q);
end
