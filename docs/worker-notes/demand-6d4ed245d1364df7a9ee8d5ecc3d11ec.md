Implement Python part 2 through the existing ctypes factory and C ABI.
Check required exports and add missing C bindings only within the owner extension.
Add bit-exact and error tests, run focused checks, then the project gate.
Initial test cannot collect until the C library is built; baseline release build started.
