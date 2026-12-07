I will inspect the verification generator, replay tests, and report within the assigned scope.
I will add independently derived per-case k values and explicit edge/example inventory checks.
I will first demonstrate the new tests fail, then regenerate data and run focused tests and the gate.
I will preserve the existing plan, public implementation, and fixture rules.
The new k-provenance replay failed on the old table as intended; replaced fixture maxima with independent per-row mirror errors and regenerated the table using the permitted oracle environment.
- 2026-12-07T02:54:36Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-a25f451bdfea4b148bce55dce8d40cd3.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
All 37 numerical functions now have analytic examples and every-coordinate nonfinite probes in both types. Added structural API examples and an inventory test; next record per-item doc/edge evidence and run full verification.
The inventory regression failed before its report rows existed, then all 23 focused tests passed in 0.05 s. Corrected signed-zero assertions and source-doc matching, split helpers to meet lint limits; clippy and generator ruff now pass. Full gate is running with checkout-local caches.
Review found the declaration scanner counted an inaccessible sealing trait; excluded nested private traits and corrected the inventory to 90 public core items. Public inventory and structural examples pass; no production API changed.
Further scanner review excluded Float implementation/test helper names: the inventory now describes only the 84 public API items. All public checks and clippy pass; the gate has passed host/no_std tests and all 48 doctests and reached binding validation.
- 2026-12-07T03:00:10Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-a25f451bdfea4b148bce55dce8d40cd3.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
Replaced the duplicated B23 list with fixture-declaration coverage, tightened per-item doc matching and finite scale checks, and kept all 23 focused tests green. The gate has passed Python, C, Go, wasm, Perl, and Excel checks so far; final current-tree gate verification follows.
