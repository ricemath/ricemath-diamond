function varargout = unitary_discrimination_copies_from_phases(prior, phases, copies)
%UNITARY_DISCRIMINATION_COPIES_FROM_PHASES  Call rm_diamond_unitary_discrimination_copies_from_phases of the C library, with broadcast.
%   out = ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     prior  prior probability of channel 1 (dimensionless)
%     phases  real value (dimensionless)
%     copies  real value (dimensionless); integer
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

[varargout{1:max(1, nargout)}] = ricemath_diamond_call('unitary_discrimination_copies_from_phases', prior, phases, copies);
end
