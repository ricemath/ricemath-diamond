function varargout = version()
%VERSION  Call rm_diamond_version of the C library, with broadcast.
%   out = ricemath.diamond.version()
%
%   Inputs (real arrays; a scalar is broadcast; single in gives single out):
%
%   Outputs:
%     out  same shape as the inputs; version: character vector
%
%   Errors: ricemath:diamond:<kind>, kind from the C error kind names; the message has
%   the Rust Display text. [out, err] returns [] and the C detail on failure.
%
%   Copyright (c) 2026 Kevin J. Rice

[varargout{1:max(1, nargout)}] = ricemath_diamond_call('version');
end
