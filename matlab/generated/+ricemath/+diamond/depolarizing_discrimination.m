function varargout = depolarizing_discrimination(prior, d, p, q)
%DEPOLARIZING_DISCRIMINATION  Call rm_diamond_depolarizing_discrimination of the C library, with broadcast.
%   out = ricemath.diamond.depolarizing_discrimination(prior, d, p, q)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     prior  prior probability of channel 1 (dimensionless)
%     d  system dimension, integer count (dimensionless)
%     p  parameter of channel 1 (dimensionless)
%     q  parameter of channel 2 (dimensionless)
%
%   Outputs:
%     out  same shape as the inputs; version: character vector
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the Rust Display text. [out, err] returns [] and the C detail on failure.
%
%   Copyright (c) 2026 Kevin J. Rice

[varargout{1:max(1, nargout)}] = ricemath_diamond_call('depolarizing_discrimination', prior, d, p, q);
end
