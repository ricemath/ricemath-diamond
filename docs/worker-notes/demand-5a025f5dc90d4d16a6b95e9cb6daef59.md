# demand-5a025f5d notes
Goal: fix gate failure ruff PLR0913/PLR0917 in tools/sverif/fresh_points.py without touching lint tables.
Plan: find functions with too many positional args, refactor to fewer args / keyword-only.
- refactored _extra_row to take case tuple; running gen + gate next
- fixed load_prefix __file__; generator reproduces tsv identically; running gate
- 2026-12-07T22:49:48Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-5a025f5dc90d4d16a6b95e9cb6daef59.md, tools/sverif/fresh_points.py.
- 2026-12-07T22:50:49Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-5a025f5dc90d4d16a6b95e9cb6daef59.md, tools/sverif/fresh_points.py.
- 2026-12-07T22:51:49Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-5a025f5dc90d4d16a6b95e9cb6daef59.md, tools/sverif/fresh_points.py.
- 2026-12-07T22:52:49Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-5a025f5dc90d4d16a6b95e9cb6daef59.md, tools/sverif/fresh_points.py.
- 2026-12-07T22:53:50Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-5a025f5dc90d4d16a6b95e9cb6daef59.md, tools/sverif/fresh_points.py.
- 2026-12-07T22:54:51Z launcher: no commit for 61 s; 425 s elapsed. Files changed so far: docs/worker-notes/demand-5a025f5dc90d4d16a6b95e9cb6daef59.md, tools/sverif/fresh_points.py.
- gate rc=0 GATE GREEN; done
