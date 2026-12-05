function varargout = pauli_diagonal_diamond(n, c)
%PAULI_DIAGONAL_DIAMOND  Call rm_diamond_pauli_diagonal_diamond of the C library, with broadcast.
%   out = ricemath.diamond.pauli_diagonal_diamond(n, c)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     n  real value (dimensionless); integer
%     c  real value (dimensionless)
%   Slices: real vectors; complex entries interleaved re, im, row-major.
%   Scalar arguments: one value. Buffer results: column vectors.
%   Bounds: lower, upper. Eigen: values, then interleaved column eigenvectors
%   stored row-major. Empty vectors follow the core input rules.
%
%   Outputs:
%     out  column vector; complex buffers interleaved re, im
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the Rust Display text. [out, err] returns [] and the C detail on failure.
%
%   Copyright (c) 2026 Kevin J. Rice

[varargout{1:max(1, nargout)}] = ricemath_diamond_call('pauli_diagonal_diamond', n, c);
end
