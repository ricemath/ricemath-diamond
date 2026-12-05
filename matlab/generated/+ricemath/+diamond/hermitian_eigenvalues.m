function out = hermitian_eigenvalues(d, a)
%HERMITIAN_EIGENVALUES  Call rm_diamond_hermitian_eigenvalues of the C library, with broadcast.
%   out = ricemath.diamond.hermitian_eigenvalues(d, a)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     d  system dimension, integer count (dimensionless)
%     a  real value (dimensionless)
%   Slices: real vectors; complex entries interleaved re, im, row-major.
%   Scalar arguments: one value. Buffer results: column vectors.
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

out = ricemath_diamond_call('hermitian_eigenvalues', d, a);
end
