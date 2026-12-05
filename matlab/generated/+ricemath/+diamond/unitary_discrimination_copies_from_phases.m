function out = unitary_discrimination_copies_from_phases(prior, phases, copies)
%UNITARY_DISCRIMINATION_COPIES_FROM_PHASES  Call rm_diamond_unitary_discrimination_copies_from_phases of the C library, with broadcast.
%   out = ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     prior  prior probability of channel 1 (dimensionless)
%     phases  real value (dimensionless)
%     copies  real value (dimensionless); integer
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

out = ricemath_diamond_call('unitary_discrimination_copies_from_phases', prior, phases, copies);
end
