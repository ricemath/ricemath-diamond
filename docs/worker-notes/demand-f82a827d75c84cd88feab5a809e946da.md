Implement the Go float helpers, Complex, and DiamondBounds using the Rust definitions.
Write fixture replays and Rust unit-test ports first, and confirm they fail without implementation.
Keep the implementation within the five assigned Go files and standard-library dependencies.
Run focused race tests and the project gate; leave commits to the launcher.
Read the Rust definitions and Go gate; complex/types have no dedicated fixtures, so replays check fixture input representation/modulus and oracle bound storage. Tests are written first and the focused race build is running.
Confirmed the tests fail with missing Complex APIs before implementation. Added all five files (350 Go lines); corrected an untyped integer in a helper test and am rerunning the focused race tests.
