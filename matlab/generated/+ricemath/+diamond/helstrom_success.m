function out = helstrom_success(d, prior, rho, sigma)
%HELSTROM_SUCCESS  Call rm_diamond_helstrom_success of the C library, with broadcast.
%   out = ricemath.diamond.helstrom_success(d, prior, rho, sigma)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     d  system dimension, integer count (dimensionless)
%     prior  prior probability of channel 1 (dimensionless)
%     rho  real value (dimensionless)
%     sigma  real value (dimensionless)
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

out = ricemath_diamond_call('helstrom_success', d, prior, rho, sigma);
end
