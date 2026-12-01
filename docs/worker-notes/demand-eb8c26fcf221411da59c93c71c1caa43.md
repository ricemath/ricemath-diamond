Document the six public functions in twirl, unitary, and witness without changing behavior.
Check repository specifications and implementation for input ranges, errors, and related APIs.
Add short runnable examples and validate doctests, rustdoc links, and the declared gate.
Keep implementation, tests, fixtures, and the project plan unchanged.
- 2026-12-01T15:44:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-eb8c26fcf221411da59c93c71c1caa43.md.
Confirmed the existing docs lack Usage and See also sections; checked specs and validation helpers. Editing only the six rustdoc blocks next.
Corrected the doc replacement to match real declarations; all 25 doctests pass. Verified all six section orders, short Usage sections, and unchanged non-rustdoc source against the starting revision. Running the full gate next.
