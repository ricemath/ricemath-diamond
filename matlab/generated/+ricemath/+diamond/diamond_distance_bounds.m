function varargout = diamond_distance_bounds(d_in, d_out, j1, j2)
%DIAMOND_DISTANCE_BOUNDS  Call rm_diamond_diamond_distance_bounds of the C library, with broadcast.
%   out = ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     d_in  real value (dimensionless); integer
%     d_out  real value (dimensionless); integer
%     j1  real value (dimensionless)
%     j2  real value (dimensionless)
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

[varargout{1:max(1, nargout)}] = ricemath_diamond_call('diamond_distance_bounds', d_in, d_out, j1, j2);
end
