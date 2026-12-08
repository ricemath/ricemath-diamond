# Worker notes: DIAMOND-XLL-3 document, unblock and README
Plan: read excel-xll/ (src, tests/harness.c, build) and README; write docs/excel-xll.md,
new excel-xll/tests/docs.c that checks the example block and registered ids against the XLL,
hook it in harness.c, add one README bullet, run tools/gate.sh, commit.
- found docs.c and harness hook already written; writing docs/excel-xll.md and README bullet next
- doc drafted; manual XLL build needed gate's native-static-libs; retrying
- 2026-12-08T01:40:15Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-8fbd28b0c0ff4a44ad3c4e2e9369e11c.md, src/complex.rs, src/eigen.rs, src/error.rs, src/float.rs, src/lib.rs, src/norms.rs, src/pauli.rs.
- found SCALAR arg-order bug in excel-xll/src/xll.c:132 (part 2, out of scope); verifying doc with a patched copy under target/
- example filled from patched XLL copy; one-line change test fails as required; running gate
