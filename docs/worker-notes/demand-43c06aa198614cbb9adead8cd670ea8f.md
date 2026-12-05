Read the project rules and preserve the assigned Excel file scope.
Write replay tests first, then add the 17 custom functions using the wasm wrapper.
Validate all bound f64 fixture results by bits and mapped Excel errors.
Run the declared gate and record replay coverage and any blockers.
Confirmed wasm ABI requires explicit slice lengths; replay will decode these into worksheet ranges.
Replay tests are written before implementation; building native results and wasm for the red test.
