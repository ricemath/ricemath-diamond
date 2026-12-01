Complete the remaining task guides and add a question-to-function index.
Use the existing guide structure and crate specifications for claims.
Mirror every new Rust example in tests/doc_examples.rs.
Check repository links, run focused tests, and finish with the project gate.
Found four existing pages and three missing README groups; added link and index criteria tests first.
- 2026-12-01T17:19:04Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-d3071fc52e614fc1a32a8bd2c628cf3d.md, tests/doc_examples.rs.
Initial focused run failed on missing guide links and index, as expected; wrote three guides with mirrored public-API examples.
All seven groups now have guides and the index maps all public functions; fixed rustfmt comma differences in copied examples. Link and coverage tests passed; running focused tests and full gate next.
Completed three remaining guides, the question/function index, and README link update. All 14 documentation tests pass; accuracy tables match the validation report; full tools/gate.sh finished GATE GREEN, including no_std and microcontroller build. No pages remain to write.
