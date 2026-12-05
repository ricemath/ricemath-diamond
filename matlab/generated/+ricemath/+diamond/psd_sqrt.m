function varargout = psd_sqrt(d, a)
%PSD_SQRT  Call rm_diamond_psd_sqrt of the C library, with broadcast.
%   out = ricemath.diamond.psd_sqrt(d, a)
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
%     out  column vector; complex buffers interleaved re, im
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the Rust Display text. [out, err] returns [] and the C detail on failure.
%
%   Copyright (c) 2026 Kevin J. Rice

[varargout{1:max(1, nargout)}] = ricemath_diamond_call('psd_sqrt', d, a);
end
