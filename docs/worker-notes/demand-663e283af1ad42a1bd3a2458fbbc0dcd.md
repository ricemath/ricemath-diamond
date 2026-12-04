Plan: add gen_mex.py, mex_core.c, call.m, miss_hit.cfg, run_tests.m, test_part1.m, gate steps, AGENTS item.
Part 1 binds only functions with scalar inputs and a scalar output (no slice, no caller buffer): 3 wrappers (+ _f32 exports).
No octave, no cargo on this host: Octave tests and the gate cannot run here; gcc -Werror on mex_core.c passes with a stub mex.h; ruff and gen_mex --check pass.
Final: all files written and committed; clang-tidy, cppcheck, miss_hit and Octave tests not run here (approval or tool missing).
