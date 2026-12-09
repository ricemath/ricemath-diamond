# Expansion after release 0.1

This is a candidate assessment, not a change to PLAN.md or an authorization to implement.
Inputs: AGENTS.md, PLAN.md (scope, exclusions, C1–C11, routes), PROVENANCE.md,
all 14 spec files, src/lib.rs public exports, and docs/sverif/dod.md (D1–D7).
The specs already include copies, state fidelity, Schatten norms, PTM, process fidelity,
unitarity, Weyl and dephasing functions; these are not new candidates even where the
root exports or original release narrative lag behind them. State fidelity is not channel fidelity.

SKIPPED: upstream documentation, neighbouring module names/docstrings and book text at
PROVENANCE.md versions; no local copy is supplied and this session prohibits network access.
No download was attempted. No complete upstream sibling inventory or upstream API equivalence
is claimed. The sibling list below is exactly the mathematical exclusions named by PLAN.md.
No source code, external dataset or numerical reference value was imported.

## Source and sizing key

- R: repository definitions in the specified PLAN.md/spec location; MIT OR Apache-2.0,
  same copyright holder. These were read directly; they supply the derivations below.
- W: Watrous, The Theory of Quantum Information, as published, per PROVENANCE.md;
  book, free online for citation, not a permissive software licence. Text not read;
  locator missing, read none. No book text/code is copied and no redistribution right is inferred.
- N: Nielsen and Chuang, Quantum Computation and Quantum Information, as published;
  book for citation, text not read, locator missing, read none; same copying restriction as W.
- G: Golub and Van Loan, Matrix Computations, as published; book for citation,
  text not read, locator missing, read none; same copying restriction as W.
- Every O uses mpmath 1.4.1, 60 digits, BSD-3-Clause; every X uses numpy 2.5.5,
  float64, BSD-3-Clause. These version/licence checks are from PROVENANCE.md,
  not a fresh upstream inspection. P means independent mathematical properties in Rust.
- No candidate requires third-party data. Any later dataset needs its own source-terms owner check.
  toqito/Qiskit/Clarabel have no installed/pinned version here; provenance records documentation
  only and MIT/Apache-2.0/Apache-2.0 respectively. No candidate depends on their API or code.
- Sizes count medium rows: a core function plus spec and independently generated oracle/fixtures
  is 1–2 m. Splits separate oracle preparation from implementation where fixture policy requires it.
  Add B=5–6 m for C (1), wasm/JS (1), pure Go (1), ctypes (1), and pyo3 (1–2).
  pyo3 is absent from the base inventory: its dependency and package design need owner approval.
  Go cgo adds 1 m if required; other existing language surfaces each need a separate scoped estimate.
  Thus a 1 m core with B is 6–7 m, a 2 m core is 7–8 m; no single task hides this work.
  Research estimates below are additional m rows, each bounded to 40 minutes of writing;
  unresolved algorithms require a new scoped continuation, never a changed task plan.

In signature sketches T: Float, C=Complex<T>, E=Error, and DB=DiamondBounds<T>.
Slices are row-major; Choi indices are input first, i*d_out+a. All outputs are caller buffers.
Every candidate remains subject to no_std, no allocation, libm only, MAX_DIM, named errors,
lint standard v1 and the independent O/X/P done bar. An SDP dependency is not authorized.

## Candidates

| Id / kind | Name and Rust signature sketch | User reason and its source | Source and licence | Oracle route | Size | Needs / owner |
|---|---|---|---|---|---|---|
| C1 Convenience | `diamond_distance_bounds_from_kraus(d_in: usize, d_out: usize, kraus1: &[C], kraus2: &[C]) -> Result<DB,E>` | Compare noisy channels without constructing their two Choi matrices from Kraus operators (R: spec/choi.yaml + spec/bounds.yaml). | R; W as published, citation only, unread. | O: difference of index-sum Choi matrices and eighe; X: vectorized Kraus outer products and SVD; P: explicit Choi pipeline and meeting Pauli bounds. | 2 m + B | Accumulate the signed Choi difference in one stack buffer; count peak nested workspace; no new tool/dependency; QUANTUM-5. Draft: proposed/diamond_distance_bounds_from_kraus.yaml. |
| C2 Convenience | `trace_distance(d: usize, rho: &[C], sigma: &[C]) -> Result<T,E>` | Avoid manual subtraction and the factor-of-two mistake when comparing states (R: PLAN.md Why this crate item 4; spec/norms.yaml). | R; W as published, citation only, unread. | O: eighe of difference; X: SVD; P: symmetry, triangle inequality, half-prior Helstrom. | 1 m + B | QUANTUM-2 already owns state trace distances; approve a small duplicate here under PLAN overlap policy; no crate dependency. Draft: proposed/trace_distance.yaml. |
| C3 Convenience | `average_gate_fidelity_to_unitary(d: usize, j: &[C], u: &[C]) -> Result<T,E>` | Compare a noisy gate to its intended gate without first conjugating the channel (R: spec/twirl.yaml + spec/choi.yaml). | R; N as published, citation only, unread. | O: double index contraction; X: Kraus sum of squared traces; P: U=I, global phase, noiseless target. | 2 m + B | QUANTUM-5 channel-to-target form; QUANTUM-3 owns two-unitary fidelity; no new tool. Draft: proposed/average_gate_fidelity_to_unitary.yaml. |
| C4 Convenience | `choi_apply(d_in: usize, d_out: usize, j: &[C], x: &[C], out: &mut [C]) -> Result<(),E>` | Evaluate an output state before choosing a witness without hand-writing the Choi contraction (R: spec/witness.yaml + spec/choi.yaml). | R; W as published, citation only, unread. | O: explicit index sums; X: independent Kraus action; P: linearity, identity, product-witness norm. | 2 m + B | QUANTUM-2 representation overlap needs owner decision; propose Hermitian x only to reuse current checks; no new tool. Draft: proposed/choi_apply.yaml. |
| C5 Convenience | `unitary_diamond_batch(phases: &[T], offsets: &[usize], out: &mut [T]) -> Result<(),E>` | Scan many calibrated phase sets using the existing phase-input distance (R: spec/unitary.yaml, repeated-call use case). | R; W as published, citation only, unread. | O: independent arc per segment; X: convex hull distance per segment; P: scalar equivalence and reordering. | 2 m + B | QUANTUM-5; approve offsets, empty-batch and partial-output-on-error contracts; no SIMD promise or new tool. |
| C6 Convenience | `depolarizing_strength_from_distance(d: usize, distance: T) -> Result<T,E>` | Recover noise strength relative to identity from a measured diamond distance (R: spec/pauli.yaml formula, inverse use case). | R; W as published, citation only, unread. | O: solve D=2*p*(d*d-1)/(d*d); X: independent forward substitution; P: round trip, endpoints. | 1 m + B | QUANTUM-5; fix convention p in [0,1], identity reference, reject d=1 where inverse is not unique; no new tool. |
| S1 Sibling | `diamond_norm(d_in: usize, d_out: usize, j: &[C]) -> Result<T,E>` (return contract unresolved) | Give a general value when Choi bounds stay apart (R: PLAN.md exclusion 1). | R; W as published, citation only, unread; possible Clarabel Apache-2.0, version unpinned, not read. | O/X: exact Pauli/unitary cases only at present; P: enclosure by bounds; general independent solver route missing. | Research >=2 m, core >=4 m + B after decision | QUANTUM-5; original exclusion still holds: allocation, dependency and solver-error certification conflict; choose separate crate or owner-approved alloc feature and interval/status API before implementation. |
| S2 Sibling | `channel_fidelity(d_in: usize, d_out: usize, j1: &[C], j2: &[C]) -> Result<T,E>` (definition unresolved) | Compare channels by fidelity rather than distance (R: PLAN.md exclusion 2). | R; W as published, citation only, unread. | O/X: unitary or replacer special cases only after definition; P: symmetry and equal-channel limit; general route missing. | Research >=2 m, core >=4 m + B | QUANTUM-5; exclusion still holds: choose worst-case entanglement fidelity versus Choi-state fidelity, squared convention and solver/certification; current state_fidelity does not settle it. |
| S3 Sibling | `cb_spectral_norm(d_in: usize, d_out: usize, j: &[C]) -> Result<T,E>` (norm convention unresolved) | Offer the other completely bounded measure named by the catalog scope (R: PLAN.md exclusion 2). | R; W as published, citation only, unread. | O/X: derive special-case matrix values after defining amplification and induced norms; P: scaling; no general oracle yet. | Research >=2 m, core >=4 m + B | QUANTUM-5; exclusion still holds: research exact definition and whether a solver is needed; no algorithm or accuracy promise yet. |
| S4 Sibling | `channel_max_relative_entropy(d_in: usize, d_out: usize, j1: &[C], j2: &[C]) -> Result<T,E>` (domain unresolved) | Quantify asymmetric channel distinguishability beyond diamond distance (R: PLAN.md exclusion 2). | R; W as published, citation only, unread. | O/X: diagonal/support-contained cases from a derived definition; P: order and equality; general route missing. | Research >=2 m, core >=4 m + B | QUANTUM-5; exclusion still holds: define channel divergence, support/infinite result, log base and solver; do not confuse state and channel variants. |
| S5 Sibling | `unitary_eigenphases(d: usize, u: &[C], phases: &mut [T]) -> Result<(),E>` | Supply the phases required by the existing distance for dimensions above two (R: PLAN.md exclusion 3). | R; G as published, citation only, unread. | O: mpmath eig then arguments; X: numpy eigvals then angle; P: spectrum reconstruction, degeneracy, phase-wrap invariance. | Research 2 m, core >=3 m + B | QUANTUM-3 proposed owner (unitary matrices); original missing-normal-eigensolver reason still holds; approve shared-helper policy without crate dependency, convergence, ordering and branch cut. |
| A1 Adjacent | `state_entropy(d: usize, rho: &[C]) -> Result<T,E>` | Diagnose mixedness of the states used for discrimination (R: spec/fidelity.yaml states and PLAN.md overlap; N textbook topic). | R; N as published, citation only, unread. | O: eighe and -sum(lambda log2 lambda); X: eigvalsh; P: pure/maximally mixed and unitary invariance. | 2 m + B in owning crate | QUANTUM-2, ricemath-qinfo, not QUANTUM-5; that checkout was not read; check existing API before scheduling; define PSD cutoff and bits; no new runtime dependency. |

## Draft contract and later validation

The four draft YAML files use the same top-level fields as spec/, with status proposed.
Their row names and test paths are suggestions, not stored task state or committed scheduling decisions.
They live outside spec/ so they do not claim implemented functions or change the release inventory.
Tests named there are future Rust integration tests, not tests added by this documentation row.
Given generated representable cases, When each proposed function runs in f32/f64,
Then O and X comparisons and the stated P properties must pass in the named test file.
Given bad dimensions, lengths, nonfinite entries and overlapping invalid arguments,
When the function runs, Then named errors must follow signature order without panic.
Given output buffers with tails, When an output function succeeds, Then the tail must remain untouched.
Each test must run under one minute; fixture generation must never call the crate under test.

C9 tolerances must be derived from an independent float mirror before a row is authorized:
use k*eps*max(1, largest absolute oracle output, argument 2-norm), not measured crate error.
The O/X/P descriptions are designs, not claims that new fixtures or algorithms were tested here.
A separate owner-authorized oracle row must handle tools/, fixture generation and MANIFEST;
function rows cannot silently cross those boundaries. Select root exports, module ownership and
binding surfaces before issuing immutable implementation packets. Count stack use through nested calls.
No new lint checker is needed for C1–C6; existing docs, spec, fixture and language checks remain mandatory.
Any new dependency, source or package version needs its licence checked and PROVENANCE.md updated
in a separately authorized row before reading or use. S1–S5 need researched acceptance bounds first.
The done-bar bindings include f32/f64, errors, independent fixture replay and examples;
pyo3 setup remains a separate owner decision. Release, publication and Petri behavior are unchanged.
The required worker record under docs/worker-notes/ is the explicit session exception to docs/sverif-only scope.

## Ranked next work and decisions before starting

1. C1 diamond_distance_bounds_from_kraus — draft proposed/diamond_distance_bounds_from_kraus.yaml; approve module/export scope, oracle row and measured stack budget; best direct channel workflow benefit.
2. C3 average_gate_fidelity_to_unitary — draft proposed/average_gate_fidelity_to_unitary.yaml; approve target convention, channel validity contract and tiny-error accuracy cases.
3. C2 trace_distance — draft proposed/trace_distance.yaml; approve QUANTUM-2 overlap and the Hermitian-only input contract before duplicating this small helper.
4. C4 choi_apply — draft proposed/choi_apply.yaml; resolve QUANTUM-2 ownership and confirm Hermitian-only inputs and output failure semantics.
5. C6 depolarizing_strength_from_distance — choose physical p range, identity reference and d=1 rejection before approving the inverse API.
6. C5 unitary_diamond_batch — demonstrate repeated-call demand and approve offset/error/buffer semantics before adding surface area.
7. S5 unitary_eigenphases — assign QUANTUM-3 ownership, research a permitted-source algorithm and prove convergence/accuracy before the multirow core work.
8. A1 state_entropy — ask QUANTUM-2 to check its existing API and decide cutoff/units; no expansion in this crate.
9. S1 diamond_norm — owner must choose solver packaging, approved dependency/version and certified return/oracle contracts; retain bounds meanwhile.
10. S2 channel_fidelity — choose the mathematical fidelity and certification route before scheduling research and implementation.
11. S4 channel_max_relative_entropy — fix state/channel definition, support and infinity representation, logarithm unit and oracle first.
12. S3 cb_spectral_norm — fix the induced/amplified norm definition and demonstrate user demand and a general independent oracle first.
