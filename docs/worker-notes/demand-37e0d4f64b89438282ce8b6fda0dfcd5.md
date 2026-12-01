Implement the root exports and deterministic fixture validation report within the release row.
Read the plan, existing replay helpers, and module tests to preserve their validation routes.
Prove the root API through a doc test, generate the report, and wire its comparison into the gate.
Check a corrupted oracle value in a scratch copy and run the project gate before finishing.
The replay helper already checks routes O/X and reports per-row failures; reuse it and catch validation panics to return exit code 1. The report needs all 23 functions, including the five seed functions.
