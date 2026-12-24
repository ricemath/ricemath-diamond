Plan: check cobol/ for 14 missing fns, add gate step, user page. Start by reading AGENTS.md and cobol/.
t+8min: read header/data; plan: cobol/test/functions.cob replaying tests/data/*.tsv for 14 fns, fix run_tests.sh (extras.cob missing), gate step, README, Languages line
- 2026-12-24T20:13:41Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-148f8efaa6d74ef780d8adcd53d86be6.md.
t+18: wrote cobol/test/functions.cob + run_tests.sh; building capi and running
t+27: functions.cob + fixed replay.cob pass (COBOL TESTS OK). next: gate step, README, Languages line, check_pages, functions.md, CHANGELOG
t+36: Languages line updated in all pages (touches go/ csharp/ etc README: needed by check_pages); demo.cob done; now generating cobol/README.md
t+40: README, check_pages, functions.md, CHANGELOG, gate demo diff done; committing
