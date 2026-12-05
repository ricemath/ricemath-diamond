function varargout = qubit_ptm_discrimination(prior, a, b)
%QUBIT_PTM_DISCRIMINATION  Call rm_diamond_qubit_ptm_discrimination of the C library, with broadcast.
%   out = ricemath.diamond.qubit_ptm_discrimination(prior, a, b)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     prior  prior probability of channel 1 (dimensionless)
%     a  real value (dimensionless)
%     b  real value (dimensionless)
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

[varargout{1:max(1, nargout)}] = ricemath_diamond_call('qubit_ptm_discrimination', prior, a, b);
end
