Document the six public functions in twirl, unitary, and witness without changing behavior.
Check repository specifications and implementation for input ranges, errors, and related APIs.
Add short runnable examples and validate doctests, rustdoc links, and the declared gate.
Keep implementation, tests, fixtures, and the project plan unchanged.
- 2026-12-01T15:44:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-eb8c26fcf221411da59c93c71c1caa43.md.
Confirmed the existing docs lack Usage and See also sections; checked specs and validation helpers. Editing only the six rustdoc blocks next.
Corrected the doc replacement to match real declarations; all 25 doctests pass. Verified all six section orders, short Usage sections, and unchanged non-rustdoc source against the starting revision. Running the full gate next.
All standard-mode tests and validation-report comparison passed; the gate is completing no_std tests and rustdoc checks. Final diff contains only the three requested rustdoc files and this required work record.
Complete: all six functions have Usage, Errors, Examples, and See also sections. All 25 doctests pass in std and no_std modes; rustdoc passes with warnings denied; the full gate ended GATE GREEN. Signatures, implementation, test files, and fixtures are unchanged.
