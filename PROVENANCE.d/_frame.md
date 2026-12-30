# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| ricemath-qinfo seed | first commit | MIT OR Apache-2.0, same copyright holder | all | the shared files copied into the seed (`src/float.rs`, `src/complex.rs`, `src/error.rs`, `src/matrix.rs`, `src/eigen.rs`, `tests/common/`, `tools/`), then changed |
| Watrous, J., The Theory of Quantum Information | as published | book, free online (cite) | text | the diamond norm, the Choi representation, the semidefinite programs; not read for the seed (`read: none`) |
| Nielsen, M. A. and Chuang, I. L., Quantum Computation and Quantum Information | as published | book (cite) | text | Pauli channels, the gate fidelity; not read for the seed (`read: none`) |
| Helstrom, C. W., Quantum Detection and Estimation Theory | as published | book (cite) | text | the discrimination of two states; not read for the seed (`read: none`) |
| Golub, G. H. and Van Loan, C. F., Matrix Computations | as published | book (cite) | text | the Jacobi method; not read for the seed (`read: none`) |
| toqito, Qiskit `quantum_info`, Clarabel | not installed | MIT, Apache-2.0, Apache-2.0 | documentation | named by the plan as references and as a solver; not installed, not read, not called |
<!-- parts -->

| Microsoft Learn, Excel C API reference | accessed 2026-12-06 | [CC BY 4.0](https://github.com/MicrosoftDocs/office-developer-client-docs/blob/main/LICENSE); [Learn terms](https://learn.microsoft.com/en-us/legal/termsofuse), explicit documentation licence controls | public reference pages only: XLOPER12, xlfRegister, xlGetName, xlFree, xlCoerce, xlAutoOpen, Excel12v, xlAddInManagerInfo12 | interface facts for independent 64-bit Windows declarations; no SDK file or sample implementation read or copied; reference root: https://learn.microsoft.com/en-us/office/client-developer/excel/excel-xll-sdk-api-function-reference |

The Rust code is written new from the mathematical definitions and the short proofs in `PLAN.md`
(sections "Unitary channels" and "Bounds"). The method details (the direct `sin(a / 2)` of the shortest
arc, the stable qubit form `(w_00 - w_11)^2 + 4 w_01 w_10`, the bounds through `|J|` and the partial
trace, the tolerance `2^-12` of the physical checks) were written in the seed session and checked
against the oracle and the float mirror.

The packages mpmath and numpy were called for values in the oracle environment (`ricemath-oracles`).
Their source was not read to write the Rust code or the mirror. scipy is in that environment but is not
used.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL, LAPACK
translations under GPL and any other GPL or LGPL code. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, of toqito, of Qiskit, of QuTiP or of an SDP solver while writing this repository.
Nothing was downloaded.

## Citations of the specifications

The specifications in `spec/` record these citations. The column "Read" has one of three values: `direct` (the author read the source), `via` (taken from another source) or `none` (no source text was read). No locator was read, so each locator is `missing`.

| Source | Used for | Locator | Read |
|---|---|---|---|
| Watrous, J., The Theory of Quantum Information | the diamond norm, the Choi representation and the semidefinite programs | missing | none |
| Nielsen, M. A. and Chuang, I. L., Quantum Computation and Quantum Information | the Pauli twirl and the gate fidelity | missing | none |
| Helstrom, C. W., Quantum Detection and Estimation Theory | the discrimination of states and of unitary channels | missing | none |
| Golub, G. H. and Van Loan, C. F., Matrix Computations | the Jacobi eigenvalue method | missing | none |
| mpmath 1.4.1 (BSD-3-Clause) | routes O and S of the generator; documentation only | routes O and S of the generator; documentation only | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
