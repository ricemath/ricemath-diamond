I will inspect the failing PyO3 source-package test and its Cargo manifest.
I will identify why maturin’s package check rejects the local shared number crate.
I will make the smallest allowed manifest or test-facing fix and run the focused test.
I will not run the full gate, which is explicitly blocked for this session.

The package test failed because its [patch.crates-io] section followed copied workspace lint tables. I moved the patch before those tables so they remain the manifest suffix expected by the test. Next I will run the focused Python package test.
