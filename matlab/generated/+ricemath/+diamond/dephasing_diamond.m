function out = dephasing_diamond(d, p, q)
%DEPHASING_DIAMOND  Call rm_diamond_dephasing_diamond of the C library, with broadcast.
%   out = ricemath.diamond.dephasing_diamond(d, p, q)
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%     d  system dimension, integer count (dimensionless)
%     p  parameter of channel 1 (dimensionless)
%     q  parameter of channel 2 (dimensionless)
%
%   Outputs:
%     out  result, same shape as the inputs; version: character vector
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the field and the reason of the C error detail.
%
%   Copyright (c) 2026 Kevin J. Rice

out = ricemath_diamond_call('dephasing_diamond', d, p, q);
end
