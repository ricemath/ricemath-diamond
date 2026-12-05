function out = weyl_channel_choi(d, p)
%WEYL_CHANNEL_CHOI  Call rm_diamond_weyl_channel_choi of the C library, with broadcast.
%   out = ricemath.diamond.weyl_channel_choi(d, p)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     d  system dimension, integer count (dimensionless)
%     p  parameter of channel 1 (dimensionless)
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

out = ricemath_diamond_call('weyl_channel_choi', d, p);
end
