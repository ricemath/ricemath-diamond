Plan: rewrite docs/matlab.md and docs/excel.md as user pages (sections per the task), keep old build and test text under "## Technical notes".
A generator (kept outside the repo) builds the 37 function sections from docs/pages/functions.md and the present tables.
Example outputs come from Octave (MEX) and from node (excel functions over the wasm), never typed by hand.
Tests: matlab/tests/test_docs.m and excel/tests/docs.test.ts run every example block and compare the printed result.
- t6: started; building wasm and capi in background.
