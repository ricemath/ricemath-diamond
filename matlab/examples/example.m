% EXAMPLE  Typical calls and the two-output error form of ricemath.diamond.
% Copyright (c) 2026 Kevin J. Rice

phases = ricemath.diamond.unitary_diamond_from_phases([0 pi / 4]);
fprintf('phases: %.12g\n', phases);
noise = ricemath.diamond.depolarizing_diamond(2, 0.1, 0.3);
fprintf('depolarizing: %.12g\n', noise);
a = [1 0 0 0 0 0 3 0];
values = ricemath.diamond.hermitian_eigenvalues(2, a);
fprintf('eigenvalues: %.12g %.12g\n', values);
norm = ricemath.diamond.trace_norm(2, a);
fprintf('trace norm: %.12g\n', norm);
noise32 = ricemath.diamond.depolarizing_discrimination(single(0.5), 2, 0.1, 0.3);
fprintf('single success: %.12g\n', noise32);
[unused, err] = ricemath.diamond.depolarizing_diamond(0, 0.1, 0.3);
fprintf('error: %.12g %s field=%s\n', err.status, err.kind_name, err.field);
