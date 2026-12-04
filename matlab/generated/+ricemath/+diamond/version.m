function out = version()
%VERSION  Call rm_diamond_version of the C library, with broadcast.
%   out = ricemath.diamond.version()
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%
%   Outputs:
%     out  result, same shape as the inputs; version: character vector
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the field and the reason of the C error detail.
%
%   Copyright (c) 2026 Kevin J. Rice

out = ricemath_diamond_call('version');
end
