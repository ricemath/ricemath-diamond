function out = copies_for_perfect_discrimination(phases)
%COPIES_FOR_PERFECT_DISCRIMINATION  Call rm_diamond_copies_for_perfect_discrimination of the C library, with broadcast.
%   out = ricemath.diamond.copies_for_perfect_discrimination(phases)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     phases  real value (dimensionless)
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

out = ricemath_diamond_call('copies_for_perfect_discrimination', phases);
end
