# SVERIF follow-ups after independent recheck

Date: 2027-01-01. Assessed base: 3cad3ce5087c048045b3b64da9c341d96d090860.
Grade B. Only unresolved work is listed here. Closed findings and their independently
rerun evidence are in the Recheck 4 ledger of report.md. A documented limit retains its
grade; a missing package, source, runtime witness or tool result is not a numerical pass.
The historical repair label `repaired` has no grading force.

| Finding | Grade | Remaining check or explicit limit |
|---|---|---|
| Finding | Grade | Evidence or remaining limit |
| F1-native | B | C, wasm, Python and Go focused runtime replay is being rechecked; no historical runtime result is counted as current evidence. |
| F1-upstream | B | E1 metadata test confirms 131 rows spanning 37 functions have per-function reasons; the retained upstream column is entirely missing. No installed independent package adapter or read permitted locator establishes an upstream API comparison. A licensed source or independent implementation is required. |
| F1-versions | B | E2: the available interpreter imports mpmath 1.3.0 and numpy 2.3.5; the requested 1.4.1 / 2.5.5 reproduction is not established. Retained reference data is unchanged. |
| F1-public-api | B | E3: cargo's installed command list has no public-api command; E1 checks declaration inventory but is not cargo-public-api output. That optional-tool result remains unavailable. |
| F1-coverage | B | E3: llvm-tools is now installed, correcting the earlier missing-tool explanation; instrumented coverage is explicitly reserved for merge tests and was not run. No coverage percentage is claimed. |
| F1-matlab | B | Example-file presence is checked by E1; MATLAB/Octave runtime validation has not yet been rechecked. The old optional have-command failure proves no runtime execution. |
| F1-no-value | B | E1: copies_error_paths proves public core NoValue. Original cgo B23 has no known deterministic supported nonconvergence witness; Panic/Unknown cannot be forced through supported core calls. Synthetic translation checks are not native triggers. |
| F1-gate | B | The worker instruction explicitly prohibits tools/gate.sh and whole-gate commands. Merge tests must run the declared gate and establish exit 0 with final line GATE GREEN; historical gate text cannot close this finding. |
