I will add a stdlib public-function rustdoc checker and wire it into the declared gate.
I will verify missing-section failures and existing crate coverage before the full gate.
I will preserve the task scope, fixtures, and dependency rules, and record validation here.
Added Rust regression tests first; implementing the checker now, then filling Complex documentation.
The initial Rust tests failed without the checker. Added the checker and documentation for all nine Complex methods; checking lint and regression results next.
