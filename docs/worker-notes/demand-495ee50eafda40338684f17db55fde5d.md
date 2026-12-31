I will inspect the failing PyO3 source-package test and its Cargo manifest.
I will identify why maturin’s package check rejects the local shared number crate.
I will make the smallest allowed manifest or test-facing fix and run the focused test.
I will not run the full gate, which is explicitly blocked for this session.

The package test failed because its [patch.crates-io] section followed copied workspace lint tables. I moved the patch before those tables so they remain the manifest suffix expected by the test. Next I will run the focused Python package test.

The test compares the copied lint-table suffix verbatim, including the root patch table when it follows those tables. To keep the check intact and the local patch valid, I moved the root patch table ahead of the workspace lint tables, matching the standalone PyO3 layout. Now I will rerun the focused test.
The focused regression now passes: `python3 -m pytest -q python/tests/test_bdd_pyo3_package.py::test_pyo3_package_builds_clean` reports 1 passed; it exercises the PyO3 offline build and clippy plus the manifest suffix assertion. `git diff --check` is clean. I did not run the full gate because this session explicitly disallows it; the manifest ordering fix is complete.
