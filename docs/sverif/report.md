# SVERIF release assessment

Assessment date: 2026-12-06. Base: 847e1447dc0b16200ecce535a71d913f99412b2c. Grade B, limited by the skipped checks below; this is not a claim that every release statement has been proved.
The retained implementation supplied 88 fresh rows for B23. Both type replays pass (13 tests total, final focused run 0.20 s); no wrong numerical result was observed. Standard-library comparison against tests/fixtures/ and tests/data/ found zero input collisions after separate f32 and f64 rounding.

Evidence commands: `cargo test --offline --locked -j 2 --test sverif` -> 13 passed; `cargo test --offline --test sverif -- --ignored` -> running 0 tests, 13 filtered out. No C/D/F defect has been demonstrated, so there are no ignored defect tests. `cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings` and Python generator lint pass.

F1 (binding replay/error subset, recheck): wasm and Python replay all B37 functions in both precisions against the 1,092-row native core transcript. wasm additionally checks every named member against successful native result bits. Go cgo replays every declared B23 pair against native bits, including eigenvectors; pure Go retains its per-module oracle/property replays and now has an explicit B37 generic inventory and public NoValue witness. Error evidence and reachability limits are mapped below. This closes D5.5–D5.7, D5.9 and D5.11 for the declared surfaces; other F1 numerical/oracle and C-boundary findings remain separate.

F1 (B): all SKIPPED statements are grouped here. Default Python reports `ModuleNotFoundError: No module named 'mpmath'`; no local package copy was identified in the checkout. The retained header records mpmath 1.3.0 rather than requested 1.4.1. Regeneration, the additional 14 spec functions, exhaustive fresh edge/property checks and upstream comparison are SKIPPED. No network download was attempted because this run forbids network. The generator's upstream argument has no adapter and reports SKIPPED. `cargo public-api` is unavailable; declaration/spec inspection is used instead. `cargo llvm-cov --summary-only` requests missing llvm-tools-preview; coverage is SKIPPED, with no correctness inference. No upstream package source was read or copied. Unavailable upstream/pyo3 inventory is not a missing-binding finding.

F2 (B, D6.2/D6.3/D6.5): docs omit per-function citation/read and f32 statements, and release inventory wording is stale. Proof: src/discrim.rs public docs contain Usage/Errors/Examples/See also but no citation/read or explicit caller-type arithmetic statement; src/lib.rs says 23 functions while `check_specs` reports 37. Do not change source in this verification row.

F3 (B, D7.2): validation completeness gap. `tests/common/mod.rs::max_diff` folds with `m.max((x-y).abs())`; a NaN residual can be discarded. The new fresh comparator rejects nonfinite output, but protected common helpers are unchanged. The fresh hermitian_eigen branch returns only eigenvalues. Its passing oracle comparison cannot prove eigenvector correctness. Generator k uses the largest existing per-function k, rather than an independently justified applicable case; corresponding numerical statements remain SKIPPED, never yes.

Binding inspection: C replay/smoke evidence is unchanged by this recheck. See the binding inventory below for wasm/Python B37, Go cgo B23, and pure Go B37. Native Panic/Unknown triggers are not claimed; status translation is tested separately from reachability.

| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 1). |
| D1.2 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 2). |
| D1.3 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 3). |
| D1.4 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 4). |
| D1.5 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 5). |
| D1.6 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 6). |
| D1.7 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 7). |
| D1.8 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 8). |
| D1.9 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 9). |
| D1.10 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 10). |
| D1.11 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 11). |
| D1.12 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 12). |
| D1.13 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 13). |
| D1.14 | yes | check_specs reports all 37 implemented; gate compiles existing module integration tests for both precisions (spec row 14). |
| D1.15 | yes | src/float.rs sealed implementations; host and no_std gate compilation. |
| D1.16 | yes | src/complex.rs public constructors/operators; src/types.rs MAX_DIM; src/lib.rs VERSION. |
| D1.17 | yes | Error matching compiled in tests/sverif.rs; core error traits compiled by gate. |
| D1.18 | yes | check_specs: 14 specs, 37 functions, 37 implemented, all consistent; rg stub search returned no matches. |
| D1.19 | yes | PLAN.md release scope and exclusions; src/lib.rs exposes exact cases and bounds. |
| D1.20 | yes | Gate host/no_std/embedded builds; src/lib.rs forbid unsafe; Cargo.toml libm-only dependency. |
| D2.1 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.2 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.3 | SKIPPED | F1 (recheck 2): analytic examples and nonfinite/parameter edges pass (R2-2); tools/sverif/fresh_points.py has no oracle route for this function, so fresh general O/X replay is not established. |
| D2.4 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.5 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.6 | SKIPPED | F1 (recheck 2): analytic examples and nonfinite/parameter edges pass (R2-2); tools/sverif/fresh_points.py has no oracle route for this function, so fresh general O/X replay is not established. |
| D2.7 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.8 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.9 | SKIPPED | F1 (recheck 2): analytic examples and nonfinite/parameter edges pass (R2-2); tools/sverif/fresh_points.py has no oracle route for this function, so fresh general O/X replay is not established. |
| D2.10 | SKIPPED | F1 (recheck 2): analytic examples and nonfinite/parameter edges pass (R2-2); tools/sverif/fresh_points.py has no oracle route for this function, so fresh general O/X replay is not established. |
| D2.11 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.12 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.13 | SKIPPED | F1 (recheck 2): analytic examples and nonfinite/parameter edges pass (R2-2); tools/sverif/fresh_points.py has no oracle route for this function, so fresh general O/X replay is not established. |
| D2.14 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.15 | yes | tools/oracle/formulas.py bounds_o/bounds_s use spectral formulas; no solver iterate. |
| D3.1 | yes | tests/sverif.rs::d3_01_float_positions_f32/_f64 (F1 fix R3-2): NaN and both infinities in every real and imaginary matrix part, scalar, phase, p, weight, Bloch and prior position give the named error; zero, negative, signed subnormal and largest finite values obey the formula. Overflow beyond range is graded in D3.18. |
| D3.2 | yes | tests/sverif.rs::d3_02_dimension_endpoints_f32/_f64: d=1,16 accepted, 0/17/usize::MAX give d; Choi products 1x16, 16x1, 4x4 accepted, 4x5 and 16x16 give d_out; unitary/Weyl d=1,4 vs 0,5; Pauli n=1,4 vs 0,5; twirl/PTM/unitarity n=1,2 vs 0,3; no panic or wrap. |
| D3.3 | yes | tests/sverif.rs::d3_03_slice_lengths_f32/_f64: length -1/+1 inputs give the input name; short values/vectors/out slices give their names; phases 0,1,16,17; empty and nonmultiple Kraus blocks. |
| D3.4 | yes | tests/sverif.rs::d3_04_output_tails_f32/_f64: sentinel tails keep their bits for eigenvalues, eigenvectors, psd_sqrt, choi_from_kraus, choi_of_unitary, choi_output_trace, weyl_channel_choi, pauli_twirl and pauli_transfer_matrix. |
| D3.5 | yes | tests/sverif.rs::d3_05_hermitian_threshold_f32/_f64: an upper entry off by exactly 64 eps m is accepted with bit-identical (lower-triangle) eigenvalues, 1.0625 times that is rejected; a diagonal imaginary part at the threshold is ignored, twice it is rejected. |
| D3.6 | yes | tests/sverif.rs::d3_06_physical_tolerance_f32/_f64: a unitary deviation of exactly 2^-12 is accepted and the next float rejected (u, v, choi_of_unitary); trace-one sigma/rho at 2^-12 vs 2^-11; unit ket inside/outside; an f32-rounded rotation is accepted in both types. |
| D3.7 | yes | tests/sverif.rs::d3_07_psd_cutoff_f32/_f64: eigenvalues -c, -c/2, 0, c are zeroed, 4c is kept as its square root, -2c gives a; diamond_lower_at sigma at -c/2 accepted, -2c gives sigma. |
| D3.8 | yes | tests/sverif.rs::d3_08_fidelity_rules_f32/_f64: rho with a negative eigenvalue gives rho, inside the cutoff accepted; a non-PSD sigma is accepted when the sandwich is nonnegative; a negative sandwich eigenvalue beyond the cutoff gives sigma, inside is accepted. |
| D3.9 | yes | tests/sverif.rs::d3_09_eigen_spectra_f32/_f64: zero, repeated and 1/1+eps spectra exact and ascending; rotated matrices at 2^+-100 (f64) and 2^+-60 (f32) within 64 eps with unit eigenvector rows. |
| D3.10 | yes | tests/sverif.rs::d3_10_phase_arcs_f32/_f64: arcs 2^-20, 1e-4, pi -/+ 1e-3, wraparound 0.1/tau-0.1, three phases beyond pi and phases near 1000 against f64 2 sin(a/2) of the rounded inputs; the qubit matrix form equals the phase form at 0.3 and 1e-3. |
| D3.11 | yes | tests/sverif.rs::d3_11_prior_endpoints_f32/_f64: all seven prior-taking functions give 1 at w=0 and w=1 and report prior first for -min, 1+eps, NaN and both infinities with later invalid inputs. |
| D3.12 | yes | tests/sverif.rs::d3_12_weights_and_scalars_f32/_f64: unnormalized Pauli/Weyl weights accepted, entries outside [0,1] give p/q; depolarizing/dephasing distances accept finite scalars outside [0,1] and scale linearly; discrimination scalars outside [0,1] are rejected. |
| D3.13 | yes | tests/sverif.rs::d3_13_schatten_p_f32/_f64 (and schatten_p_range): p=1 equals the trace norm, 1+eps, 1e6 and MAX accepted; 1-eps, 0, -1, NaN and both infinities give p; spectra at 2^+-100 (f64) and 2^+-60 (f32) give the finite expected value. |
| D3.14 | yes | tests/sverif.rs::d3_14_copy_limits_f32/_f64 (and copies_error_paths): copies=0 gives copies; singleton/equal phases give NoValue; arcs straddling pi/u32::MAX give NoValue exactly when from_u32(u32::MAX) a < pi in the caller type. |
| D3.15 | yes | tests/sverif.rs::d3_15_minimal_count_f32/_f64: arcs down to 1e-9 (f32 counts above 2^24) and pi/k up to k=2^30 satisfy from_u32(N) a >= pi and from_u32(N-1) a < pi in the caller type. |
| D3.16 | yes | tests/sverif.rs::d3_16_bounds_extremes_f32/_f64: diamond_bounds with d_in=1 and with d_out=1, distance bounds, trace and operator norm at 1, 2^60 and 2^-60 within 64 eps. |
| D3.17 | yes | tests/sverif.rs::d3_17_error_fields_f32/_f64: a table of public calls reaches every InvalidInput name (d, d_in, d_out, a, b, c, j, j1, j2, rho, sigma, ket, values, vectors, out, kraus, u, v, phases, prior, copies, n, p, q) in signature order; the NoValue witness is zero-arc certainty. The 64-sweep solver NoValue path has no natural public witness and is not claimed. |
| D3.18 | yes | tests/sverif.rs::d3_18_range_against_f64_f32/_f64: trace_norm at 2^-160 to 2^160 equals the f64 value within 64 eps where it is in the caller-type range, and is never NaN or a wrong finite value outside it; phases that collapse in f32 equal f64 on the same rounded input (representation loss, not instability). |
| D4.1 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.2 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.3 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.4 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.5 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.6 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.7 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.8 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.9 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.10 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.11 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.12 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.13 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.14 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.15 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.16 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.17 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.18 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.19 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.20 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D4.21 | SKIPPED | Existing gate property tests are evidence for sampled cases; requested fresh independent property sweep not established (F1). |
| D5.1 | SKIPPED | capi/tests/replay.rs FUNCTIONS covers B23; smoke.c covers further functions, but exhaustive B37 fixture replay not established (F1). |
| D5.2 | SKIPPED | F1: exhaustive specified edge/error/binding probe not established; existing gate tests alone do not prove every quantified case. |
| D5.3 | SKIPPED | F1: exhaustive specified edge/error/binding probe not established; existing gate tests alone do not prove every quantified case. |
| D5.4 | SKIPPED | wasm/tests/replay.mjs and check-types.mjs run in gate; full B37 entry/error inventory not established (F1). |
| D5.5 | yes | wasm/tests/replay.mjs: all native statuses/detail fields plus explicit InvalidInput argument order, deterministic NoValue, unknown function and malformed-call BAD_CALL; status names and DiamondError class data checked at the boundary. |
| D5.6 | yes | go/cgo/diamondcgo_test.go::TestPureFunctionInventory instantiates B37 at float32/float64 and checks MaxDim/Version; existing go/*_test.go replay each module against generated oracle rows. Native bit equality applies to cgo, while pure Go uses its documented oracle bounds. |
| D5.7 | yes | TestAgreement checks pure Go/cgo fixture InvalidInput fields at both precisions; TestBoundaryErrorOrder checks n before p before q for both implementations; TestPureFunctionInventory checks public NoValue type, reason and errors.Is at both precisions. |
| D5.8 | yes | go/cgo/diamondcgo_test.go call dispatch covers base B23, both types; TestAgreement in gate. |
| D5.9 | yes | TestNativeReplay checks every declared cgo function against native result bits/error fields; TestBoundaryErrorOrder checks nonnull empty slices and argument order; TestStatusClasses tests both core classifications and explicit fallback codes/names for C-only classes. |
| D5.10 | yes | python/tests/test_replay.py _LAYOUTS enumerates B37; FUNCTIONS retrieves both precisions; test_every_function_covered runs in gate. |
| D5.11 | yes | python/tests/test_replay.py compares all native statuses/fields/bits; test_part2.py has real InvalidInput/NoValue, raw ctypes NullPointer ordering, every exception translator class, unknown-kind fallback, optional detail, recovery and unavailable-library tests. |
| D5.12 | yes | Assessment restricted to declarations present; no absent pyo3/SIMD/open-row finding. |
| D6.1 | SKIPPED | check_fn_docs passes required sections; exhaustive per-item units/range/layout review is not established (F1). |
| D6.2 | yes | closed (F2): spec/*.md carry source, locator and read status per citation (tests/fn_docs.rs::given_public_functions_when_docs_checked_then_precision_rule_and_read_status_are_stated passes); no spec claims a read source. The crate docs state the rule once; per-function prose in src/discrim.rs is unchanged. |
| D6.3 | yes | closed (F2): src/lib.rs states the caller-type arithmetic rule and the published-f64-coefficient rule; fn_docs test passes. |
| D6.4 | partial | Core inventory checked item by item below; binding inventory remains SKIPPED (F1). |
| D6.5 | yes | closed (F2): src/lib.rs now says 37 public functions, 23 at the crate root; tests/fn_docs.rs release-wording test passes. |
| D7.1 | yes | Fresh generator calls repository mpmath/numpy formulas; no Rust/native call. Header records mpmath 1.3.0; version-specific checks remain F1. |
| D7.2 | yes | closed (F3): tests/common/mod.rs::max_diff rejects NaN; tests/replay_guard.rs and tests/sverif.rs eigenvectors_reconstruct_f32/f64 pass (cargo test --offline --test sverif: 17 passed, 0 ignored). |
| D7.3 | SKIPPED | Gate existing fixture/property tests plus fresh B23 replay; exhaustive B37 fresh O/X/P inventory not established (F1). |
| D7.4 | yes | Run-local TMPDIR/XDG_CACHE_HOME gate exited 0; final line GATE GREEN. |
| D7.5 | yes | Protected source/fixtures unchanged; no service/log access; focused tests finish in 0.06 seconds. |

Gate outcome: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh` exited 0; last line `GATE GREEN`. Rust, no_std, docs, 90 Python tests, 573 C smoke checks, Go race/cross-builds, 1092 wasm replay rows, 403 Perl tests and 25 Excel Node tests passed. MATLAB checks emitted `have: command not found` and did not establish MATLAB validation; this is an additional F1 SKIPPED tool check. The gate script remains unchanged.

## Recheck 1

Base: b3f671c. Fix rows 1 to 3 merged. No test in tests/sverif.rs is ignored, so no `#[ignore]` was removed. `cargo test --offline --test sverif` -> 17 passed, 0 ignored; `cargo test --offline --test fn_docs` -> 10 passed.
Tools: `python3 -I -c 'import mpmath'` fails; `~/.venvs/sverif/bin/python -I tools/sverif/fresh_points.py` runs (mpmath 1.4.1), rewrote 88 rows, header now records 1.4.1, and sverif tests still pass on the regenerated file.
F2 closed, F3 closed (evidence in the table). F1 stays open: wasm, Go and Python replay tests show no change since the base (only capi/tests/replay.rs changed), D2.x per-case k, D5.x and D6.1/D6.4 exhaustive probes remain SKIPPED. No code defect found.

SVERIF: B 2026-12-06 b3f671c

## Binding replay and error evidence (R2-1)

Given each declared numerical binding function, when the replay runs in both precisions, then wasm and Python match native core bits for all B37; Go cgo matches native bits for every declared B23 function. The transcript is produced by the existing `fixture_results` example from generated fixture/data inputs, never hand-entered results. Coverage requires successful rows, so an error-only row cannot satisfy value coverage. `TestCgoFunctionInventory` checks cgo declarations against the replay table. Python checks its public exports against its replay layouts; wasm checks all named members as well as numbered `call`. Pure Go is an independent standard-library implementation: its existing per-module tests use oracle bounds rather than universal Rust bit equality.

The following inventory maps every numerical function to replay evidence. Every row has wasm `replay.mjs` numbered and named-member evidence and Python `test_replay.py` evidence at f32/f64. “cgo” means `TestNativeReplay` at both precisions; “absent” means the function is not declared in the cgo wrapper. The pure Go column names the existing module replay suite, with both generic signatures also instantiated by `TestPureFunctionInventory`.

| Core function | Go cgo | Pure Go replay suite |
|---|---|---|
| `pauli_diagonal_diamond` | cgo | `go/pauli_test.go` |
| `pauli_channel_diamond` | cgo | `go/pauli_test.go` |
| `qubit_ptm_diamond` | cgo | `go/pauli_test.go` |
| `depolarizing_diamond` | cgo | `go/pauli_test.go` |
| `unitary_diamond_from_phases` | cgo | `go/unitary_test.go` |
| `unitary_diamond_qubit` | cgo | `go/unitary_test.go` |
| `unitary_discrimination_from_phases` | cgo | `go/discrim_test.go` |
| `unitary_discrimination_qubit` | cgo | `go/discrim_test.go` |
| `hermitian_eigenvalues` | cgo | `go/eigen_test.go` |
| `hermitian_eigen` | cgo | `go/eigen_test.go` |
| `psd_sqrt` | cgo | `go/eigen_test.go` |
| `trace_norm` | cgo | `go/norms_test.go` |
| `operator_norm` | cgo | `go/norms_test.go` |
| `helstrom_success` | cgo | `go/norms_test.go` |
| `choi_from_kraus` | cgo | `go/choi_test.go` |
| `choi_of_unitary` | cgo | `go/choi_test.go` |
| `choi_output_trace` | cgo | `go/choi_test.go` |
| `diamond_bounds` | cgo | `go/bounds_test.go` |
| `diamond_distance_bounds` | cgo | `go/bounds_test.go` |
| `diamond_lower_at` | cgo | `go/witness_test.go` |
| `diamond_lower_product` | cgo | `go/witness_test.go` |
| `pauli_twirl` | cgo | `go/twirl_test.go` |
| `average_gate_fidelity` | cgo | `go/twirl_test.go` |
| `schatten_norm` | absent | `go/norms_test.go` |
| `state_fidelity` | absent | `go/norms_test.go` |
| `weyl_channel_diamond` | absent | `go/pauli_test.go` |
| `dephasing_diamond` | absent | `go/pauli_test.go` |
| `weyl_channel_choi` | absent | `go/pauli_test.go` |
| `pauli_transfer_matrix` | absent | `go/twirl_test.go` |
| `process_fidelity` | absent | `go/twirl_test.go` |
| `unitarity` | absent | `go/twirl_test.go` |
| `unitary_diamond_copies_from_phases` | absent | `go/discrim_test.go` |
| `unitary_discrimination_copies_from_phases` | absent | `go/discrim_test.go` |
| `copies_for_perfect_discrimination` | absent | `go/discrim_test.go` |
| `pauli_channel_discrimination` | absent | `go/discrim_test.go` |
| `depolarizing_discrimination` | absent | `go/discrim_test.go` |
| `qubit_ptm_discrimination` | absent | `go/discrim_test.go` |

Given each error kind, when boundary/error tests run, then the class and argument field/order follow the base contract. Status translation probes below are explicitly synthetic where the native entry cannot be triggered safely by a supported input.

| Error kind | wasm | Go | Python |
|---|---|---|---|
| InvalidInput | Native transcript status/field replay; explicit d then p then q probes. | Pure/cgo fixture replay; `TestBoundaryErrorOrder` n then p then q; cgo `TestStatusClasses` checks encoded-position fallback and `errors.Is`. | Native replay compares C-position-adjusted status and field; `test_errors` and `test_null_pointer_boundary_order` check class, reason and position. |
| NoValue | Native copies rows and explicit equal-phase call give kind 2, empty field, nonempty reason. | Pure `CopiesForPerfectDiscrimination` equal phases produces real `NoValueError` with exact reason and `errors.Is`. cgo B23 exposes only numerical nonconvergence paths: no supported deterministic input witness is asserted; `TestStatusClasses` injects kind 2 to exercise its translator. | Native replay and `test_errors` equal-phase call verify real `NoValueError` and exact reason; translator probe checks marked detail data. |
| NullPointer | Unreachable from numbered calls: arguments/results are module-owned vectors, no caller data pointers. Status-name and DiamondError boundary probes check kind 3. | Unreachable from safe wrappers: `pointer` supplies a nonnull element even for nil/empty slices, and outputs/detail have owned storage. Empty-slice probes reach InvalidInput; injected kind 3 preserves fallback numeric code/name. Pure Go has no C pointers. | Public numerical wrappers allocate ctypes buffers, so they cannot pass null data pointers. Raw bound C function probes supply null a/out pointers, verify first-pointer order before invalid d, then `check` raises `NullPointerError`. Null optional detail is accepted. |
| Panic | A native wasm panic traps; the numbered dispatcher does not catch it and return kind 4. Status-name and DiamondError probes cover translation only. | No valid-input panic trigger is known. C std catches internal panics; producing one requires an implementation fault. `TestStatusClasses` injects kind 4 and checks explicit fallback. Pure Go does not translate panics into core error classes. | No valid-input panic trigger is known; C std reports kind 4 only for an internal panic. Public `check` with injected kind 4 verifies `PanicError`, position and marked/unmarked detail data. |
| Unknown | Current core has only InvalidInput/NoValue; the fallback needs a future variant. Kind 5 and unknown numeric kind status-name/DiamondError probes cover translation only. | Current core cannot emit kind 5 through supported calls; `TestStatusClasses` injects 5 and an unrecognized kind and checks C fallback names/codes. Pure Go declares only its two core error types. | Current core cannot emit Unknown through supported calls. Public `check` probes kinds 5 and 127 and verifies `UnknownError`; missing native library separately raises `LibraryNotFoundError`. |

Focused evidence: Python replay/part2, 97 passed (1.19 s); full Python gate suite, 100 passed (2.37 s); wasm, 1,092 native rows with equal bits; five focused Go replay/inventory/error tests passed (0.092 s), and golangci-lint reported zero issues. Go native replay checks all B23 pairs, including every eigenvector component. All added test cases complete well below one minute; no ignored tests or implementation changes were added.

Final gate evidence: `XDG_CACHE_HOME=<run-local cache> GOLANGCI_LINT_CACHE=<run-local cache> nice -n 10 tools/gate.sh` exited 0 and its final line was `GATE GREEN`. Cache environment variables only redirect writable tool caches. Go race suites passed (pure 2.403 s, cgo 2.351 s); wasm replay matched 1,092 rows. The existing MATLAB optional checks printed `have: command not found` and were not executed; this task does not claim MATLAB validation.

## Core edge and example inventory (R2-2)

Given a fresh row, when `tests/sverif.rs::fresh_points_f32/f64` replays it, then k is the smallest power of two at least max(32, 8 times its own mirror error in eps*scale units). The generator uses `tools/oracle/mirror.py`, independently of Rust and fixture maxima; both errors are retained so replay checks the derivation. mpmath 1.4.1 at 60 digits and numpy 2.5.5 generated 88 rows. Original fixture files and oracle sources are unchanged; no reference value was typed. Route X is compared to O before replay.

Given each core public item, when `tests/sverif.rs::public_inventory_has_checked_example_or_skipped_reason` reads declarations, then exactly one of the 84 rows below records checked example evidence or a nonempty SKIPPED reason, with separate doc/edge assessments. All 37 numerical functions have analytic scalar, identity-channel or completely depolarizing-channel examples in both types. `examples_and_nonfinite_edges_f32/f64` probes NaN and both infinities at every coordinate. `invalid_dimensions_and_parameters_f32/f64` covers zero, above-limit and usize::MAX dimensions, empty phase/qubit/PTM inputs, and all seven prior APIs at endpoints and just outside the range. `public_structural_examples` exercises every Float method/constant, Complex constructor/method, arithmetic operator, structural field, and both Error variants and their Display/Error traits. Rustdoc examples compile in the gate. CHECKED edge cells describe the listed probes. SKIPPED: the full finite boundary, length, output-tail and physical-threshold cross-product remains unproved; existing focused tests cover additional cases but are not upgraded to an exhaustive claim.

D2.1/2/4/5/7/8/11/12/14 have fresh O/X replay with per-case k. D2.3/6/9/10/13 have checked analytic examples and nonfinite/parameter edges; fresh general O/X for these extra functions remains SKIPPED because the generator has only B23 oracle routes. D6.1 is assessed per core item below; missing explicit units/layout wording remains SKIPPED. D6.4 is checked for all core items. SKIPPED: per-item binding example/doc inventories are outside this core finding; exhaustive C/wasm/Go/Python/Perl/MATLAB/Excel maps remain open in F1.

| Core item | Example evidence | Units/range/layout assessment | Edge evidence |
|---|---|---|---|
| `bounds::diamond_bounds` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/bounds.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `bounds::diamond_distance_bounds` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/bounds.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `choi::choi_from_kraus` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/choi.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `choi::choi_of_unitary` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/choi.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `choi::choi_output_trace` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/choi.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `complex::Complex` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::abs` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::conj` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::is_finite` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::new` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::norm_sqr` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::one` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::real` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::scale` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::zero` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `discrim::copies_for_perfect_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::depolarizing_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::pauli_channel_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::qubit_ptm_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_diamond_copies_from_phases` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_discrimination_copies_from_phases` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_discrimination_from_phases` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_discrimination_qubit` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `eigen::hermitian_eigen` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/eigen.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `eigen::hermitian_eigenvalues` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | SKIPPED: explicit units not established in this item rustdoc; see src/eigen.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `eigen::psd_sqrt` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | SKIPPED: explicit units not established in this item rustdoc; see src/eigen.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `error::Error` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `error::InvalidInput` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `error::NoValue` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::EPSILON` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::Float` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::HALF` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::INFINITY` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::MANTISSA_DIGITS` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::MAX` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::MIN_POSITIVE` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::NAN` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::ONE` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::TWO` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::ZERO` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::abs` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::cos` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::exp` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::exponent` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::floor` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::from_f64` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::from_u32` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::from_usize` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::hypot` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::is_finite` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::is_nan` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::ln` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::log2` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::max` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::min` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::powf` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::scale_pow2` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::sin` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::sqrt` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::to_f64` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `lib::VERSION` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `norms::helstrom_success` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::operator_norm` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | SKIPPED: explicit units not established in this item rustdoc; see src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::schatten_norm` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | SKIPPED: explicit units not established in this item rustdoc; see src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::state_fidelity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::trace_norm` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::dephasing_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | SKIPPED: explicit units not established in this item rustdoc; see src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::depolarizing_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::pauli_channel_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::pauli_diagonal_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::qubit_ptm_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::weyl_channel_choi` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | SKIPPED: explicit units not established in this item rustdoc; see src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::weyl_channel_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | SKIPPED: explicit units not established in this item rustdoc; see src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::average_gate_fidelity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::pauli_transfer_matrix` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::pauli_twirl` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::process_fidelity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::unitarity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `types::DiamondBounds` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `types::MAX_DIM` | CHECKED: public_structural_examples (both float types) | SKIPPED: structural units/layout not applicable; exhaustive per-item range wording review remains open | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `unitary::unitary_diamond_from_phases` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/unitary.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `unitary::unitary_diamond_qubit` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/unitary.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `witness::diamond_lower_at` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/witness.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `witness::diamond_lower_product` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/witness.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |

## Recheck 2

Base: b0924fe. Fix rows R2-1 (binding replay and errors) and R2-2 (edge, example and doc inventory) merged. The merge left conflict markers between the R2-1 and R2-2 sections of this report; this row removed the three marker lines and kept both sections unchanged. A machine cache path in the R2-1 gate evidence is replaced by `<run-local cache>`.
Ignored tests: tests/sverif.rs has no `#[ignore]`, so none was removed. `cargo test --offline --test sverif` -> 23 passed, 0 failed, 0 ignored (0.16 s); `cargo test --offline --test sverif -- --ignored` -> 0 run, 23 filtered out.
Tools: `python3 -I -c 'import mpmath'` now succeeds, but the default interpreter has mpmath 1.3.0 and numpy 2.3.5, not the requested 1.4.1/2.5.5. `python3 -I tools/sverif/fresh_points.py` wrote 88 rows; 21 rows and the header differed only in their generated columns, and `cargo test --offline --test sverif` still passed 23 of 23 on that output. The committed file generated with mpmath 1.4.1 and numpy 2.5.5 was restored, because the version-pinned interpreter could not be started in this run. The generator has no upstream adapter (`--upstream-src` reports SKIPPED); `cargo public-api` and llvm-tools coverage remain unavailable; MATLAB checks remain unexecuted (`have: command not found`).

| Finding | State | Evidence |
|---|---|---|
| F1, binding replay and error subset (D5.5 to D5.7, D5.9, D5.11) | closed | R2-1 section above; gate wasm replay 1,092 rows equal bits, Go `TestNativeReplay`/`TestBoundaryErrorOrder`/`TestStatusClasses`, Python `test_replay.py`/`test_part2.py`. |
| F1, core per-case k and inventory subset (D2.1, D2.2, D2.4, D2.5, D2.7, D2.8, D2.11, D2.12, D2.14) | closed | R2-2 section above; `fresh_points_f32/f64` and `public_inventory_has_checked_example_or_skipped_reason` pass. |
| F1, remaining SKIPPED statements (D2.3, D2.6, D2.9, D2.10, D2.13, D3.1 to D3.14, D3.16 to D3.18, D3.15, D4.1 to D4.21, D5.1 to D5.4, D6.1, D6.4 binding part, D7.3) | open, grade B | No new proof in this row. Fresh O/X routes exist only for B23; exhaustive edge, property and C/wasm inventories and per-item units/range wording are not established. No wrong result was observed, so no failing test is ignored. |
| F2, F3 | closed | Recheck 1. |

Grade: B, the grade of the only open finding (F1). No code defect found; follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-07 b0924fe
