function out = diamond_distance_bounds(d_in, d_out, j1, j2)
%DIAMOND_DISTANCE_BOUNDS  Call rm_diamond_diamond_distance_bounds of the C library, with broadcast.
%   out = ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     d_in  real value (dimensionless); integer
%     d_out  real value (dimensionless); integer
%     j1  real value (dimensionless)
%     j2  real value (dimensionless)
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

out = ricemath_diamond_call('diamond_distance_bounds', d_in, d_out, j1, j2);
end
