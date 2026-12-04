function out = version()
%VERSION  Version text of the C library (equal to the crate version).
%   out = ricemath.diamond.version()
%
%   Outputs:
%     out  character vector, for example the text of Cargo.toml version
%
%   Errors: none.
%
%   Copyright (c) 2026 Kevin J. Rice

out = ricemath_diamond_call('version');
end
