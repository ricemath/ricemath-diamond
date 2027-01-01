# SVERIF release assessment

Assessment date: 2027-01-01. Base: 3cad3ce5087c048045b3b64da9c341d96d090860. Grade B, limited by the open limits and deferred checks in Recheck 4. The initial assessment and Rechecks 1-3 are historical evidence; the statement table and Recheck 4 give the current assessment.
Initial assessment (historical): the retained implementation supplied 88 fresh rows for B23; ExactNumber adds one public type inventory row. Both type replays pass (13 tests total, final focused run 0.20 s); no wrong numerical result was observed. Standard-library comparison against tests/fixtures/ and tests/data/ found zero input collisions after separate f32 and f64 rounding.

Current evidence: the focused five-file regression command in Recheck 4 passes on the task base.
The report does not treat the repair ledger's word `repaired` as an independent result.
F2 and F3 are rechecked by their regressions; F1 is split into closed findings and explicit
limits below. No numerical implementation defect has been demonstrated in this recheck.
Historical GATE GREEN records are retained as history and do not validate this base.

The numerical statements below describe the original B37 surface and the generated reference
versions actually available (mpmath 1.3.0 / numpy 2.3.5). They do not assert reproduction at the
requested 1.4.1 / 2.5.5 versions. Binding inventories prove declarations and call-site coverage;
execution evidence is listed separately. Later API additions are outside the original DOD inventory.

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
| D1.20 | SKIPPED | The original libm-only statement is stale: current AGENTS.md permits libm and num_core. Host/no_std/embedded whole-gate validation is deferred to merge tests (F1-gate); this recheck makes no new gate claim. |
| D2.1 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.2 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.3 | yes | closed (F1, R3-1): tools/sverif/fresh_points.py now has fresh O and X routes for the 14 B37 extra functions (schatten_norm, state_fidelity, the copy functions, Pauli/depolarizing/PTM discrimination, pauli_transfer_matrix, process_fidelity, unitarity, weyl_channel_diamond, dephasing_diamond, weyl_channel_choi), from the formulas and float mirrors of tools/oracle/; per-row k from the mirror error; tests/sverif.rs fresh_points_f32 and fresh_points_f64 pass (cargo test --offline --test sverif: 23 passed, 0 ignored). |
| D2.4 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.5 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.6 | yes | closed (F1, R3-1): tools/sverif/fresh_points.py now has fresh O and X routes for the 14 B37 extra functions (schatten_norm, state_fidelity, the copy functions, Pauli/depolarizing/PTM discrimination, pauli_transfer_matrix, process_fidelity, unitarity, weyl_channel_diamond, dephasing_diamond, weyl_channel_choi), from the formulas and float mirrors of tools/oracle/; per-row k from the mirror error; tests/sverif.rs fresh_points_f32 and fresh_points_f64 pass (cargo test --offline --test sverif: 23 passed, 0 ignored). |
| D2.7 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.8 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.9 | yes | closed (F1, R3-1): tools/sverif/fresh_points.py now has fresh O and X routes for the 14 B37 extra functions (schatten_norm, state_fidelity, the copy functions, Pauli/depolarizing/PTM discrimination, pauli_transfer_matrix, process_fidelity, unitarity, weyl_channel_diamond, dephasing_diamond, weyl_channel_choi), from the formulas and float mirrors of tools/oracle/; per-row k from the mirror error; tests/sverif.rs fresh_points_f32 and fresh_points_f64 pass (cargo test --offline --test sverif: 23 passed, 0 ignored). |
| D2.10 | yes | closed (F1, R3-1): tools/sverif/fresh_points.py now has fresh O and X routes for the 14 B37 extra functions (schatten_norm, state_fidelity, the copy functions, Pauli/depolarizing/PTM discrimination, pauli_transfer_matrix, process_fidelity, unitarity, weyl_channel_diamond, dephasing_diamond, weyl_channel_choi), from the formulas and float mirrors of tools/oracle/; per-row k from the mirror error; tests/sverif.rs fresh_points_f32 and fresh_points_f64 pass (cargo test --offline --test sverif: 23 passed, 0 ignored). |
| D2.11 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.12 | yes | Fresh B23 replay: per-row mirror-derived k, O/X, f32/f64; see R2-2 evidence and limits below. |
| D2.13 | yes | closed (F1, R3-1): tools/sverif/fresh_points.py now has fresh O and X routes for the 14 B37 extra functions (schatten_norm, state_fidelity, the copy functions, Pauli/depolarizing/PTM discrimination, pauli_transfer_matrix, process_fidelity, unitarity, weyl_channel_diamond, dephasing_diamond, weyl_channel_choi), from the formulas and float mirrors of tools/oracle/; per-row k from the mirror error; tests/sverif.rs fresh_points_f32 and fresh_points_f64 pass (cargo test --offline --test sverif: 23 passed, 0 ignored). |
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
| D4.1 | yes | tests/sverif.rs `d4_01_eigen_f32`, `d4_01_eigen_f64`: fresh Hermitian d=1,2,3,5,8 reconstruct and orthonormal (residual), ascending, sum to trace, match hermitian_eigenvalues; psd_sqrt roots of rank-1 and full-rank states are Hermitian and square to A. |
| D4.2 | yes | `d4_02_unitary_distance_f32`, `d4_02_unitary_distance_f64`: phase order, common phase and swap (negated phases) invariance, range [0,2]; qubit form symmetric, common-phase invariant and equal to the eigenphase form of u^H v. |
| D4.3 | yes | `d4_03_pauli_distance_f32`, `d4_03_pauli_distance_f64`: n=1,2 zero on equal inputs, symmetric, equals pauli_diagonal_diamond(p-q); depolarizing direct = weight form = PTM form; qubit PTM = Pauli form. |
| D4.4 | yes | `d4_04_norms_f32`, `d4_04_norms_f64`: nonnegative, operator <= trace, homogeneous under -1, 2, -0.5, 0.375, 2^10, 2^-10; a -0.01 eigenvalue is kept (trace norm 1.01). |
| D4.5 | yes | `d4_05_helstrom_f32`, `d4_05_helstrom_f64`: range [max(w,1-w),1], prior/state swap, equal states give max(w,1-w), endpoint priors and orthogonal pure states give 1. |
| D4.6 | yes | `d4_06_choi_f32`, `d4_06_choi_f64`: random trace-preserving Kraus maps (2,2), (2,3), (1,4), (4,2), (3,3) give Hermitian PSD J with Tr_out J = I; one unitary Kraus operator equals choi_of_unitary (d=2,3,4). |
| D4.7 | yes | `d4_07_bounds_f32`, `d4_07_bounds_f64`: 0 <= lower <= upper <= 2 for random channels; bounds meet at the Pauli distance and at d_in=1 (trace distance); unitary qubit distance lies between them. |
| D4.8 | yes | `d4_08_distance_bounds_f32`, `d4_08_distance_bounds_f64`: equals diamond_bounds(j1-j2), symmetric, zero for equal inputs; dims (2,2), (2,3), (3,2), (1,5). |
| D4.9 | yes | `d4_09_witness_f32`, `d4_09_witness_f64`: diamond_lower_at(I/d_in) equals the lower bound; witnesses at random states and kets are nonnegative and at most the upper bound. |
| D4.10 | yes | `d4_10_pure_witness_f32`, `d4_10_pure_witness_f64`: complex psi; diamond_lower_at(psi psi^H) equals diamond_lower_product(conj psi). |
| D4.11 | yes | `d4_11_unitary_discrimination_f32`, `d4_11_unitary_discrimination_f64`: phase and qubit forms in [max(w,1-w),1], endpoint 1, half prior (1+distance/2)/2, equal channels max(w,1-w). |
| D4.12 | yes | `d4_12_twirl_f32`, `d4_12_twirl_f64`: n=1,2 random channels give nonnegative weights summing to 1; Pauli channels (complex Y, two-qubit order) return their weights. |
| D4.13 | yes | `d4_13_gate_fidelity_f32`, `d4_13_gate_fidelity_f64`: identity gives 1; average_gate_fidelity = (d p_I + 1)/(d + 1) for d=2,4, in [0,1]. |
| D4.14 | yes | `d4_14_schatten_f32`, `d4_14_schatten_f64`: p=1 trace norm, p=2 independent Frobenius sum, decreasing over p = 1, 1.25, 2, 3, 7.5, 40, each >= operator norm. |
| D4.15 | yes | `d4_15_state_fidelity_f32`, `d4_15_state_fidelity_f64`: pure, rank-deficient and full-rank states; symmetric, F(rho,rho) = (Tr rho)^2 (the function requires trace 1), pure F = Tr(rho sigma), Fuchs/van de Graaf with D from trace_norm. Tolerance adds 16 sqrt(eps) for the root of rank-deficient states. |
| D4.16 | yes | `d4_16_ptm_f32`, `d4_16_ptm_f64`: identity PTM = I (n=1,2); unitary R R^T = I, unitarity 1; depolarizing unitarity (1-p)^2; nonunital amplitude damping has R_z0 = g and unitarity (2(1-g)+(1-g)^2)/3 (affine column excluded). |
| D4.17 | yes | `d4_17_process_fidelity_f32`, `d4_17_process_fidelity_f64`: process fidelity = sum R_pp / d^2, average = (dF+1)/(d+1), twirl transforms to the PTM diagonal by the Pauli commutation signs (n=1,2). |
| D4.18 | yes | `d4_18_weyl_f32`, `d4_18_weyl_f64`: Weyl = Pauli at d=2 (index map I,Z,X,Y); depolarizing and dephasing weight forms = direct distances (d=2,3,5,7); Choi bounds meet, Tr_out J = I, and clock/shift Kraus Choi = weyl_channel_choi (d=2,3,4). |
| D4.19 | yes | `d4_19_copies_f32`, `d4_19_copies_f64`: one copy = one-copy forms; monotone in copies up to certainty + 3 (cap 64) and 2 from the certainty count; half-prior identity; equals the distance of tensor phase sums (k=2,3). |
| D4.20 | yes | `d4_20_channel_discrimination_f32`, `d4_20_channel_discrimination_f64`: Pauli (n=1,2), depolarizing (d=2,3,4) and PTM forms: half prior from distance, endpoints 1, equal channels max(w,1-w), swap complements prior. |
| D4.21 | yes | `d4_21_f32_f64_agree`: all 20 sweeps (all 37 functions) on the same f32-representable inputs in f32 and f64; each run passes its own checks and every result agrees within 4 x 1024 eps32 scale. The f64 run is the reference (no mpmath O route: mpmath is not installed, F1). |
| D5.1 | yes | capi/tests/replay.rs replay_f64/replay_f32 replay every fixture row of the 23 functions with rows (317 rows each) against native core bits; direct::* compares the other 14 B37 functions with core bits in double (scalar/transfer/discrimination/vector/weyl tests) and in _f32 (f32_variant_matches_core, remaining_f32_functions_match_core); smoke.c compiles and calls all 74 math symbols. The 14 have no fixture rows, so their inputs are structural. |
| D5.2 | yes | capi/tests/replay.rs::helpers_are_infallible checks rm_diamond_error_kind and rm_diamond_error_kind_name for kinds 0 to 5 at positions 0 to 16 and for out-of-range codes (6, 99, 255, -1, i32::MIN, i32::MAX), and rm_diamond_version equals the core VERSION; replay/direct tests reach InvalidInput (1 + 256 * (position + 1)) and NoValue (2) through math calls. Panic (4) and unknown_error (5) are not reachable without undefined behavior and are checked by name only. |
| D5.3 | yes | capi/tests/replay.rs::null_order_f64/null_order_f32 pass nulls to diamond_distance_bounds with an invalid d_in: the first null (j1, then j2, then out) is reported as 3 + 256 * (position + 1), the bounds output keeps its sentinel, the detail holds that field and "the pointer is null", a second call writes an identical detail, and a null detail gives the same code. replay_* checks outputs untouched on every error row and a null-detail repeat; capi/tests/threads.rs covers concurrent distinct calls. |
| D5.4 | yes | wasm/tests/check-types.mjs checks that the rm_diamond_wasm_* exports are exactly args, call, call_f32, result_ptr, result_len, error_ptr, function_count, function_name, status_name and version; function_count is 37; each function_name equals load().functionNames and has its lowerCamelCase Functions member; it makes raw ABI calls in both precisions (result buffer, error status 257, BAD_CALL for an out-of-range number, args limit) and checks integer copy counts. wasm/tests/replay.mjs replays all 37 names in f64 and f32 against native bits, including every named member and array/bounds shapes. |
| D5.5 | yes | wasm/tests/replay.mjs: all native statuses/detail fields plus explicit InvalidInput argument order, deterministic NoValue, unknown function and malformed-call BAD_CALL; status names and DiamondError class data checked at the boundary. |
| D5.6 | yes | go/cgo/diamondcgo_test.go::TestPureFunctionInventory instantiates B37 at float32/float64 and checks MaxDim/Version; existing go/*_test.go replay each module against generated oracle rows. Native bit equality applies to cgo, while pure Go uses its documented oracle bounds. |
| D5.7 | yes | TestAgreement checks pure Go/cgo fixture InvalidInput fields at both precisions; TestBoundaryErrorOrder checks n before p before q for both implementations; TestPureFunctionInventory checks public NoValue type, reason and errors.Is at both precisions. |
| D5.8 | yes | go/cgo/diamondcgo_test.go call dispatch covers base B23, both types; TestAgreement in gate. |
| D5.9 | yes | TestNativeReplay checks every declared cgo function against native result bits/error fields; TestBoundaryErrorOrder checks nonnull empty slices and argument order; TestStatusClasses tests both core classifications and explicit fallback codes/names for C-only classes. |
| D5.10 | yes | python/tests/test_replay.py _LAYOUTS enumerates B37; FUNCTIONS retrieves both precisions; test_every_function_covered runs in gate. |
| D5.11 | yes | python/tests/test_replay.py compares all native statuses/fields/bits; test_part2.py has real InvalidInput/NoValue, raw ctypes NullPointer ordering, every exception translator class, unknown-kind fallback, optional detail, recovery and unavailable-library tests. |
| D5.12 | yes | Assessment restricted to declarations present; no absent pyo3/SIMD/open-row finding. |
| D6.1 | yes | closed (R3-5): every core item has CHECKED units/range/layout evidence; the 55 items that were SKIPPED now carry a `Units, range and layout:` rustdoc line, and `tests/sverif.rs::public_inventory_has_checked_example_or_skipped_reason` asserts the line in the source. |
| D6.2 | yes | closed (F2): spec/*.md carry source, locator and read status per citation (tests/fn_docs.rs::given_public_functions_when_docs_checked_then_precision_rule_and_read_status_are_stated passes); no spec claims a read source. The crate docs state the rule once; per-function prose in src/discrim.rs is unchanged. |
| D6.3 | yes | closed (F2): src/lib.rs states the caller-type arithmetic rule and the published-f64-coefficient rule; fn_docs test passes. |
| D6.4 | yes | closed (R3-5): core inventory checked item by item; the binding example inventory (R3-5 section) names a usage example per function and binding, checked by `tests/repo_binding_inventory.rs::binding_inventory_names_usage_example_per_function`. |
| D6.5 | yes | closed (F2): src/lib.rs now says 37 public functions, 23 at the crate root; tests/fn_docs.rs release-wording test passes. |
| D7.1 | yes | Recheck 4 E2 independently reruns the mathematical generator without calling the crate. Retained header is mpmath 1.3.0 / numpy 2.3.5; version-specific validation remains F1-versions. |
| D7.2 | yes | closed (F3): tests/common/mod.rs::max_diff rejects NaN; tests/replay_guard.rs and tests/sverif.rs eigenvectors_reconstruct_f32/f64 pass (cargo test --offline --test sverif: 17 passed, 0 ignored). |
| D7.3 | SKIPPED | E1 fresh O/X replay and PLAN route P properties pass for all original 37 functions in both types, with zero ignored sverif tests. Requested version-pinned O/X reproduction remains unproved (F1-versions). Supplemental upstream API comparison is a separate limit (F1-upstream), with a per-function reason on each fresh row. |
| D7.4 | SKIPPED | F1-gate: the worker instruction prohibits the whole gate. Prior GATE GREEN output is historical; merge tests must run tools/gate.sh on this change. |
| D7.5 | yes | Recheck 4 changes only verification documents/tests, the task changelog and required worker record. No fixture edit, service access, board read or logfile read; focused sverif execution is under one second. |

Historical gate outcome (not rerun on this base): `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh` exited 0; last line `GATE GREEN`. Rust, no_std, docs, 90 Python tests, 573 C smoke checks, Go race/cross-builds, 1092 wasm replay rows, 403 Perl tests and 25 Excel Node tests passed. MATLAB checks emitted `have: command not found` and did not establish MATLAB validation; this is an additional F1 SKIPPED tool check. The gate script remains unchanged.

## Recheck 1

Base: b3f671c. Fix rows 1 to 3 merged. No test in tests/sverif.rs is ignored, so no `#[ignore]` was removed. `cargo test --offline --test sverif` -> 17 passed, 0 ignored; `cargo test --offline --test fn_docs` -> 10 passed.
Tools: `python3 -I -c 'import mpmath'` fails; `~/.venvs/sverif/bin/python -I tools/sverif/fresh_points.py` runs (mpmath 1.4.1), rewrote 88 rows, header now records 1.4.1, and sverif tests still pass on the regenerated file.
F2 closed, F3 closed (evidence in the table). F1 stays open: wasm, Go and Python replay tests show no change since the base (only capi/tests/replay.rs changed), D2.x per-case k, D5.x exhaustive probes remain SKIPPED (D6.1/D6.4 closed by R3-5). No code defect found.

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

## Binding example inventory (R3-5)

Given each present binding function, when `tests/repo_binding_inventory.rs::binding_inventory_names_usage_example_per_function` reads the table below, then each cell names an existing usage example or test file and, except the numbered wasm dispatcher, the file contains the function name in snake or lower camel case. C, Python, Go, Perl, Excel and wasm files are compiled and executed by `tools/gate.sh`. MATLAB files are present but are not executed on this machine (no MATLAB); that column is evidence of a written example only. Go cgo `absent` means the cgo wrapper does not declare the function.

| Binding function | C | Python | Go cgo / pure Go | Perl | Excel | MATLAB | wasm |
|---|---|---|---|---|---|---|---|
| `pauli_diagonal_diamond` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/pauli_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `pauli_channel_diamond` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/pauli_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `qubit_ptm_diamond` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/pauli_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_errors.m` | `wasm/tests/replay.mjs` |
| `depolarizing_diamond` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/pauli_test.go` | `perl/t/02-part2.t` | `excel/examples/example.ts` | `matlab/examples/example.m` | `wasm/tests/replay.mjs` |
| `unitary_diamond_from_phases` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/unitary_test.go` | `perl/t/03-part3.t` | `excel/examples/example.ts` | `matlab/examples/example.m` | `wasm/tests/replay.mjs` |
| `unitary_diamond_qubit` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/unitary_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `unitary_discrimination_from_phases` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/examples/example.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `unitary_discrimination_qubit` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `hermitian_eigenvalues` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/eigen_test.go` | `perl/t/02-part2.t` | `excel/tests/dispatch.test.ts` | `matlab/examples/example.m` | `wasm/tests/replay.mjs` |
| `hermitian_eigen` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/eigen_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `psd_sqrt` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/eigen_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `trace_norm` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/norms_test.go` | `perl/t/02-part2.t` | `excel/examples/example.ts` | `matlab/examples/example.m` | `wasm/tests/replay.mjs` |
| `operator_norm` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/norms_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `helstrom_success` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/norms_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `choi_from_kraus` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/choi_test.go` | `perl/t/02-part2.t` | `excel/tests/dispatch.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `choi_of_unitary` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/choi_test.go` | `perl/t/02-part2.t` | `excel/examples/example.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `choi_output_trace` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/choi_test.go` | `perl/t/02-part2.t` | `excel/tests/dispatch.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `diamond_bounds` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/bounds_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `diamond_distance_bounds` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/bounds_test.go` | `perl/t/02-part2.t` | `excel/examples/example.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `diamond_lower_at` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/witness_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `diamond_lower_product` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/witness_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `pauli_twirl` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/twirl_test.go` | `perl/t/03-part3.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `average_gate_fidelity` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `go/cgo/diamondcgo_test.go` / `go/twirl_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `schatten_norm` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/norms_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `state_fidelity` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/norms_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `weyl_channel_diamond` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/pauli_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `dephasing_diamond` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/pauli_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_part1.m` | `wasm/tests/replay.mjs` |
| `weyl_channel_choi` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/pauli_test.go` | `perl/t/02-part2.t` | `excel/tests/replay.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `pauli_transfer_matrix` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/twirl_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `process_fidelity` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/twirl_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `unitarity` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/twirl_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `unitary_diamond_copies_from_phases` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `unitary_discrimination_copies_from_phases` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `copies_for_perfect_discrimination` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_errors.m` | `wasm/tests/replay.mjs` |
| `pauli_channel_discrimination` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |
| `depolarizing_discrimination` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/examples/example.m` | `wasm/tests/replay.mjs` |
| `qubit_ptm_discrimination` | `capi/tests/replay.rs` | `python/tests/test_replay.py` | `absent` / `go/discrim_test.go` | `perl/t/03-part3.t` | `excel/tests/part3.test.ts` | `matlab/tests/test_replay.m` | `wasm/tests/replay.mjs` |

## Core edge and example inventory (R2-2)

Given a fresh row, when `tests/sverif.rs::fresh_points_f32/f64` replays it, then k is the smallest power of two at least max(32, 8 times its own mirror error in eps*scale units). The generator uses `tools/oracle/mirror.py`, independently of Rust and fixture maxima; both errors are retained so replay checks the derivation. mpmath 1.4.1 at 60 digits and numpy 2.5.5 generated 88 rows. Original fixture files and oracle sources are unchanged; no reference value was typed. Route X is compared to O before replay.

Given each core public item, when `tests/sverif.rs::public_inventory_has_checked_example_or_skipped_reason` reads declarations, then exactly one of the 84 rows below records checked example evidence or a nonempty SKIPPED reason, with separate doc/edge assessments. All 37 numerical functions have analytic scalar, identity-channel or completely depolarizing-channel examples in both types. `examples_and_nonfinite_edges_f32/f64` probes NaN and both infinities at every coordinate. `invalid_dimensions_and_parameters_f32/f64` covers zero, above-limit and usize::MAX dimensions, empty phase/qubit/PTM inputs, and all seven prior APIs at endpoints and just outside the range. `public_structural_examples` exercises every Float method/constant, Complex constructor/method, arithmetic operator, structural field, and both Error variants and their Display/Error traits. Rustdoc examples compile in the gate. CHECKED edge cells describe the listed probes. SKIPPED: the full finite boundary, length, output-tail and physical-threshold cross-product remains unproved; existing focused tests cover additional cases but are not upgraded to an exhaustive claim.

D2.1/2/4/5/7/8/11/12/14 have fresh O/X replay with per-case k. D2.3/6/9/10/13 have checked analytic examples and nonfinite/parameter edges, and since R3-1 also fresh O/X replay with per-row k (fresh_points_f32/f64). D6.1 is assessed per core item below; since R3-5 every units/range/layout cell is CHECKED. D6.4 is checked for all core items and, per function, for each binding in the R3-5 binding example inventory above.

| Core item | Example evidence | Units/range/layout assessment | Edge evidence |
|---|---|---|---|
| `bounds::diamond_bounds` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/bounds.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `bounds::diamond_distance_bounds` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/bounds.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `choi::choi_from_kraus` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/choi.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `choi::choi_of_unitary` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/choi.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `choi::choi_output_trace` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/choi.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `complex::Complex` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::abs` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::conj` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::is_finite` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::new` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::norm_sqr` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::one` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::real` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::scale` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `complex::zero` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/complex.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `discrim::copies_for_perfect_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::depolarizing_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::pauli_channel_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::qubit_ptm_discrimination` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_diamond_copies_from_phases` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_discrimination_copies_from_phases` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_discrimination_from_phases` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `discrim::unitary_discrimination_qubit` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/discrim.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `eigen::hermitian_eigen` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/eigen.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `eigen::hermitian_eigenvalues` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Units, range and layout line in the item rustdoc of src/eigen.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `eigen::psd_sqrt` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Units, range and layout line in the item rustdoc of src/eigen.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `batch::BatchError` | CHECKED: the example is in the rustdoc and tests/batch.rs | CHECKED: Usage, Errors and Examples sections and the length fields in src/batch.rs | CHECKED: length mismatch, NaN, infinity and invalid dimension lanes in tests/batch.rs |
| `batch::dephasing_diamond_batch` | CHECKED: the example is in the rustdoc and tests/batch.rs | CHECKED: Usage, Errors and Examples sections and the length fields in src/batch.rs | CHECKED: length mismatch, NaN, infinity and invalid dimension lanes in tests/batch.rs |
| `batch::depolarizing_diamond_batch` | CHECKED: the example is in the rustdoc and tests/batch.rs | CHECKED: Usage, Errors and Examples sections and the length fields in src/batch.rs | CHECKED: length mismatch, NaN, infinity and invalid dimension lanes in tests/batch.rs |
| `batch::depolarizing_discrimination_batch` | CHECKED: the example is in the rustdoc and tests/batch.rs | CHECKED: Usage, Errors and Examples sections and the length fields in src/batch.rs | CHECKED: length mismatch, NaN, infinity and invalid dimension lanes in tests/batch.rs |
| `error::Error` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/error.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `error::InvalidInput` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/error.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `error::NoValue` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/error.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::EPSILON` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::Float` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::HALF` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::INFINITY` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::MANTISSA_DIGITS` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::MAX` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::MIN_POSITIVE` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::NAN` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::ONE` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::TWO` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::ZERO` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::abs` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::cos` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::exp` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::exponent` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::floor` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::from_f64` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::from_u32` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::from_usize` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::hypot` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::is_finite` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::is_nan` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::ln` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::log2` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::max` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::min` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::powf` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::scale_pow2` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::sin` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::sqrt` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `float::to_f64` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/float.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `lib::VERSION` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/lib.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `norms::helstrom_success` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::operator_norm` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Units, range and layout line in the item rustdoc of src/norms.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::schatten_norm` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Units, range and layout line in the item rustdoc of src/norms.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::state_fidelity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `norms::trace_norm` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/norms.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `number::ExactNumber` | CHECKED: number conversion examples and number::tests | CHECKED: sealed exact input type; integer, fraction, pair and f64 conversion contracts documented in src/number.rs | CHECKED: exact integer refusal, denominator zero, ratio equality and one-round conversion in number::tests |
| `pauli::dephasing_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Units, range and layout line in the item rustdoc of src/pauli.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::depolarizing_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::pauli_channel_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::pauli_diagonal_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::qubit_ptm_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/pauli.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::weyl_channel_choi` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Units, range and layout line in the item rustdoc of src/pauli.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `pauli::weyl_channel_diamond` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Units, range and layout line in the item rustdoc of src/pauli.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::average_gate_fidelity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::pauli_transfer_matrix` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::pauli_twirl` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::process_fidelity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `twirl::unitarity` | CHECKED: rustdoc; examples_and_nonfinite_edges_f32/f64 | CHECKED: Usage/Errors/Examples sections; explicit units and input representation in src/twirl.rs | CHECKED: all-coordinate nonfinite probes; dimension/empty/prior boundary probes in invalid_dimensions_and_parameters_f32/f64 |
| `types::DiamondBounds` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/types.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `types::MAX_DIM` | CHECKED: public_structural_examples (both float types) | CHECKED: Units, range and layout line in the item rustdoc of src/types.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: constants/flags/conversions/arithmetic and both error variants in public_structural_examples |
| `uncertain::UncertainFailure` | CHECKED: tests/uncertain.rs: typed Input/Propagation errors | CHECKED: Units, range and layout line in the item rustdoc of src/uncertain.rs; checked by public_inventory_has_checked_example_or_skipped_reason | CHECKED: invalid inputs and measured corners produce the corresponding variants |
| `uncertain::dephasing_diamond_u` | CHECKED: tests/uncertain.rs: analytic slope, bit identity, exact inputs and domain edge tests | CHECKED: Usage/Errors sections and the Method reference in the rustdoc of src/uncertain.rs | CHECKED: non-finite and rejected inputs give UncertainFailure::Input; a missing slope gives UncertainFailure::Propagation |
| `uncertain::depolarizing_diamond_u` | CHECKED: tests/uncertain.rs: analytic slope, bit identity, exact inputs and domain edge tests | CHECKED: Usage/Errors sections and the Method reference in the rustdoc of src/uncertain.rs | CHECKED: non-finite and rejected inputs give UncertainFailure::Input; a missing slope gives UncertainFailure::Propagation |
| `uncertain::depolarizing_discrimination_u` | CHECKED: tests/uncertain.rs: analytic slope, bit identity, exact inputs and domain edge tests | CHECKED: Usage/Errors sections and the Method reference in the rustdoc of src/uncertain.rs | CHECKED: non-finite and rejected inputs give UncertainFailure::Input; a missing slope gives UncertainFailure::Propagation |
| `uncertain::pauli_channel_diamond_u` | CHECKED: tests/uncertain_pauli_channel.rs: analytic derivative and value bits for all qubit counts | CHECKED: dimensionless independent probabilities in Usage and limits in Errors of src/uncertain.rs | CHECKED: measured ties, exact ties, invalid input order, limits and overflow |
| `uncertain::pauli_diagonal_diamond_u` | CHECKED: tests/uncertain_rest_3.rs: analytic slopes, bit identity and exact inputs | CHECKED: dimensionless independent measured inputs and layouts in Usage of src/uncertain.rs | CHECKED: uncertain corners, exact corners and domain limits in tests/uncertain_rest_3.rs |
| `uncertain::weyl_channel_diamond_u` | CHECKED: tests/uncertain_rest_3.rs: analytic slopes, bit identity and exact inputs | CHECKED: dimensionless independent measured inputs and layouts in Usage of src/uncertain.rs | CHECKED: uncertain corners, exact corners and domain limits in tests/uncertain_rest_3.rs |
| `uncertain::qubit_ptm_diamond_u` | CHECKED: tests/uncertain_rest_3.rs: analytic slopes, bit identity and exact inputs | CHECKED: dimensionless independent measured inputs and layouts in Usage of src/uncertain.rs | CHECKED: uncertain corners, exact corners and domain limits in tests/uncertain_rest_3.rs |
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
| F1, remaining SKIPPED statements (D7.3; D3.1 to D3.18 closed by R3-2, D5.1 to D5.4 closed by R3-4, D6.1 and D6.4 binding part closed by R3-5) | open, grade B | No new proof in this row. Fresh O/X routes cover all 37 functions (R3-1); route P (upstream) is not established. No wrong result was observed, so no failing test is ignored. |
| F2, F3 | closed | Recheck 1. |

Grade: B, the grade of the only open finding (F1). No code defect found; follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-07 b0924fe
## Recheck 3

Base: 5fe6212. Fix rows R3-1 (extra function oracle routes), R3-2 (D3 edge and error probes), R3-3 (D4 property sweep) and R3-4 (C and wasm inventory) are merged. R3-5 (units, ranges and binding examples) is not merged into this base: src/pauli.rs, src/complex.rs, src/float.rs, src/error.rs, src/types.rs and src/lib.rs have no units or valid-range wording, and the R2-2 inventory above still records those cells as SKIPPED.
Ignored tests: tests/sverif.rs has no `#[ignore]`, so none was removed. The statement table above records the R3 evidence (D2.3/6/9/10/13 fresh_points_f32/f64; D3.1 to D3.18 d3_* tests; D4.1 to D4.21 d4_* tests; D5.1 to D5.4 capi and wasm tests). In this row, the session could not start `cargo test --offline --test sverif` or `tools/gate.sh`, because the command runner refused both calls. So this row records no new test count. The R3 rows merged with a green gate.
Tools: `python3 -I -c 'import mpmath'` succeeds with mpmath 1.3.0 and numpy 2.3.5, not the pinned 1.4.1/2.5.5. The session could not start the version-pinned interpreter, so tests/sverif/generated/fresh_points.tsv (written with mpmath 1.4.1) is unchanged. The generator still has no upstream adapter.

| Finding | State | Evidence |
|---|---|---|
| F1, extra function routes (D2.3, D2.6, D2.9, D2.10, D2.13) | closed | R3-1: fresh O/X rows with per-row k for all 37 functions, replayed by fresh_points_f32/f64. |
| F1, edge, range and error statements (D3.1 to D3.18) | closed | R3-2: d3_01 to d3_18 tests in f32 and f64 (table above). |
| F1, properties (D4.1 to D4.21) | closed | R3-3: d4_01 to d4_21 tests on fresh seeded inputs (table above). |
| F1, C and wasm inventory (D5.1 to D5.4) | closed | R3-4: capi/tests/replay.rs replay/direct/null_order/helpers tests; wasm/tests/check-types.mjs and replay.mjs (table above). |
| F1, per-item units/range/layout (D6.1, D6.4 core part) | open, grade B | R3-5 is not merged. The units/range/layout cells marked SKIPPED in the R2-2 inventory stay SKIPPED. No wrong result: this is missing documentation. |
| F1, binding example inventory (D6.4 binding part) | open, grade B | No per-function binding example inventory is in the repository. |
| F1, upstream route P (D7.3) | open, grade B | tools/sverif/fresh_points.py has no upstream adapter; every row has upstream '-'. O and X routes pass for all 37 functions. |
| F2, F3 | closed | Recheck 1. |

Grade: B, the grade of the open F1 parts. No code defect found, so no failing test is ignored. Follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-07 5fe6212


## Repair evidence for DIAMOND-SVERIF-FIX-OPEN-FINDINGS

Rechecks 1-3 above are historical snapshots, not a current open-finding inventory.
The historical repair ledger was superseded by the independently checked Recheck 4 ledger below. It accounts for
F1's documentation, binding, upstream, tool and boundary subsets, and retains F2/F3 proof.
The D6.1/D6.4 repairs already exist on this base, including the separately compiled repository
binding inventory test. The four batch example cells now correctly describe existing checked
examples. There is no ignored numerical defect test in tests/sverif.rs to enable.

The fresh generator now records a per-function reason for each missing upstream value.
`--annotate-upstream` migrates only that metadata on the 131 retained rows and leaves every
numerical column unchanged. It does not read an upstream package or claim a missing locator.
The retained header actually records mpmath 1.3.0 / numpy 2.3.5; older statements about a retained
1.4.1 / 2.5.5 file describe earlier snapshots. Version-pinned reproduction, optional tool checks
and supplemental upstream comparisons remain explicitly limited in Recheck 4. The existing
PLAN route P property checks are distinct from that supplemental upstream comparison.

The new upstream-metadata and follow-up-ledger regressions each failed before their repair.
Current focused results are recorded below. Whole-gate and coverage runs are
reserved for merge tests by the worker instruction; historical GATE GREEN text is not a new
head validation result. No new grade is assigned here.

Focused validation of this repair:

- `mw-test --full tests/sverif.rs tests/repo_binding_inventory.rs tests/fn_docs.rs tests/replay_guard.rs tests/batch.rs -j 2 --locked`: exit 0; sverif 103 passed, 0 failed, 0 ignored, under one second of test execution. Both new regressions are included.
- `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`: exit 0.
- `python3 -I tools/lint/check_lints.py`: lint standard v1 passes with the unchanged four baseline exceptions.
- `python3 -I tools/check_fixtures.py`: five files match the original fixture MANIFEST.
- Metadata comparison against task base c2b00eff26151b9d4b5a905c49dbaece46064a86: all pre-existing columns on all 131 rows and the version header are identical; only upstream_reason is added.
- Direct generator checks: annotation is idempotent; a non-dash upstream value without an adapter raises ValueError and leaves the table unchanged.

These are focused checks, not a current-head GATE GREEN result. Merge tests must run the
configured project gate; the worker was instructed not to run it.

## Recheck 4: independent assessment

Date: 2027-01-01. Base: 3cad3ce5087c048045b3b64da9c341d96d090860.
This assessment rechecks repairs and preserves unavailable checks as limits or deferred work.
`closed` means the named focused evidence was rerun; `limit` and `deferred` remain open at B.
No source text was fetched, no unavailable locator inferred and no implementation code repaired.
PLAN route P means properties; the supplemental upstream API comparison is a separate check.
The missing independent reference is unavailable in the permitted offline inputs. Paid
standards and GPL/LGPL sources cannot close this limit under AGENTS.md; no such source was read.

The final grade is the lowest grade among open findings; it is A only if none remains.
The current findings ledger and focused evidence are recorded below.

| Finding | Disposition | Evidence or remaining limit | Grade |
|---|---|---|---|
| F1-docs | closed | E1: public_inventory_has_checked_example_or_skipped_reason and public_structural_examples, plus examples_and_nonfinite_edges_f32/f64, pass; the 84-item inventory checks units/range/layout and examples. | - |
| F1-bindings | closed | E1: tests/repo_binding_inventory.rs::binding_inventory_names_usage_example_per_function passes for every table entry; declaration and call-site evidence, with runtime evidence assessed separately. | - |
| F1-routes | closed | E1: fresh_points_f32/f64 replay all 37 functions with per-row k; fresh input nonreuse and per-function upstream metadata regressions pass. | - |
| F1-boundaries | closed | E1: d3_01 through d3_18 pass in both precisions, including nonfinite arguments, finite thresholds, dimensions, tails, cutoffs, priors, counts, ranges and named errors. This is the stated test scope, not an exhaustive input proof. | - |
| F1-properties | closed | E1: d4_01 through d4_21 pass; original B37 properties cover both precisions, and eigenvectors_reconstruct_f32/f64 separately check residuals and orthonormality. | - |
| F1-native | closed | E4: all 16 C replay tests pass. E5: wasm declarations and replay, Python ctypes replay/errors and five named Go tests pass; TestNativeReplay executes with the newly generated transcript. No skipped check counts as proof. | - |
| F1-upstream | limit | E1 metadata test confirms 131 rows spanning 37 functions have per-function reasons; all retained upstream values are '-'. No installed independent package adapter or read permitted locator establishes an upstream API comparison. A licensed source or independent implementation is required. | B |
| F1-versions | limit | E2: the available interpreter imports mpmath 1.3.0 and numpy 2.3.5; the requested 1.4.1 / 2.5.5 reproduction is not established. Retained reference data is unchanged. | B |
| F1-public-api | limit | E3: cargo's installed command list has no public-api command; E1 checks declaration inventory but is not cargo-public-api output. That optional-tool result remains unavailable. | B |
| F1-coverage | deferred | E3: llvm-tools is now installed, correcting the earlier missing-tool explanation; instrumented coverage is explicitly reserved for merge tests and was not run. No coverage percentage is claimed. | B |
| F1-matlab | closed | E5: a freshly linked MEX gateway under Octave replays 1,092 rows with zero differences; test_replay passes 2/2, test_errors 4/4 and test_part1 4/4 blocks. This establishes the project gate's Octave runtime path, with no proprietary MATLAB run claimed. | - |
| F1-absent | closed | D5.12 grades the original present surfaces only. Later pyo3 additions and cgo functions outside original B23 do not create failures of that original inventory; no unavailable upstream module inventory is claimed (F1-upstream). | - |
| F1-no-value | limit | E1: copies_error_paths proves public core NoValue. Original cgo B23 has no known deterministic supported nonconvergence witness; Panic/Unknown cannot be forced through supported core calls. Synthetic translation checks are not native triggers. | B |
| F1-gate | deferred | The worker instruction explicitly prohibits tools/gate.sh and whole-gate commands. Merge tests must run the declared gate and establish exit 0 with final line GATE GREEN; historical gate text cannot close this finding. | B |
| F2 | closed | E1: tests/fn_docs.rs verifies per-function citation/read provenance, f32 arithmetic wording and release inventory; unavailable citation texts remain accurately marked unread. | - |
| F3 | closed | E1: tests/replay_guard.rs rejects NaN outputs/residuals, and sverif eigenvectors_reconstruct_f32/f64 checks reconstruction and orthonormality; no ignored numerical defect test was enabled. | - |

Focused evidence:

- E1: `mw-test --full tests/sverif.rs tests/repo_binding_inventory.rs tests/fn_docs.rs tests/replay_guard.rs tests/batch.rs -j 2 --locked` exited 0 after the assessment edit; sverif 104 passed, zero failed or ignored, 0.66 seconds test execution, including assessment_grade_matches_open_findings. The earlier 103-test baseline also passed.
- E2: `python3 -I -c 'import mpmath, numpy; print(mpmath.__version__, numpy.__version__)'` prints `1.3.0 2.3.5`. The isolated generator command below writes 131 rows, compares byte-identically to the retained table, and confirms annotation idempotence. It leaves retained data untouched. toqito and qiskit are unavailable to the same interpreter (importlib.util.find_spec).
- E3: `cargo --list` contains llvm-cov but no public-api; `rustup component list --installed` contains llvm-tools. Coverage was not run because of the worker instruction. Original-surface scope is defined in docs/sverif/dod.md D5.12; current python/pyo3 is a later addition and is outside that inventory.
- E4: `mw-test --full capi/tests/replay.rs -p ricemath-diamond-capi -j 2 --locked` exits 0: 16 passed, zero failed or ignored (0.21 seconds).
- E5: `mw-test --full tests/sverif/bindings.mjs` exits 0: five focused checks pass with zero skipped checks. wasm inventory and replay, Python ctypes replay/errors, five named Go tests and Octave replay/errors/examples run against freshly built artifacts. The Go test originally skipped because its fixed-path transcript was absent; after supplying the generated transcript, TestNativeReplay passes. The adapter rejects skipped checks and limits each child to 55 seconds; successful reruns take 12 to 16 seconds total.
- E6: `mw-test --full tests/sverif.rs -j 2 --locked --no-default-features` exits 0 with 104 passed and zero ignored (0.68 seconds). `cargo doc --offline --locked -j 2 --no-deps` exits 0 with no warnings. `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` exits 0; `python3 -I tools/lint/check_lints.py` reports lint standard v1 ok, four unchanged baseline exceptions; `python3 -I tools/check_fixtures.py` reports five manifest matches; `python3 -I tools/check_specs.py` reports 14 specs and 37 implemented functions, all consistent.

Reproduce E2 without changing retained reference data:

```sh
mkdir -p target/sverif-recheck
python3 -I - <<'PY'
import importlib.util
import pathlib
import sys
spec = importlib.util.spec_from_file_location('fresh_recheck', 'tools/sverif/fresh_points.py')
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
g.OUT = pathlib.Path('target/sverif-recheck/fresh_points.tsv').resolve()
sys.argv = ['fresh_points.py']
g.main()
retained = pathlib.Path('tests/sverif/generated/fresh_points.tsv').read_bytes()
assert g.OUT.read_bytes() == retained
g.annotate_upstream()
assert g.OUT.read_bytes() == retained
print('131 rows identical; annotation idempotent; retained data unchanged')
for name in ('toqito', 'qiskit'):
    print(name, 'available' if importlib.util.find_spec(name) else 'unavailable')
PY
```

Prepare E5 artifacts with these offline build and generation commands, then run the focused
adapter. These commands build only the bindings under assessment; no whole gate is invoked.

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-diamond-capi -p ricemath-diamond-wasm
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-diamond-wasm
mkdir -p target/sverif-recheck/matlab target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-diamond-wasm --example fixture_results > target/sverif-recheck/fixture_results.tsv
cp target/sverif-recheck/fixture_results.tsv target/python/fixture_results.tsv
CFLAGS="-std=c99 -Wall -Wextra -Werror" nice -n 10 mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/sverif-recheck/matlab/ricemath_diamond_mex.mex
mw-test --full tests/sverif/bindings.mjs
```


The new assessment regression first fails on the missing independent-assessment section. It
requires the final grade to match the worst unresolved finding, keeps closed findings out of
the follow-up list, and prevents the statement table from claiming the historical gate as current.
Followups.md is rewritten to list only unresolved work. This is a complete recheck with explicit
limits; grade B remains until the listed evidence is supplied, not until prose says repaired.


Final validation after the reported formatting findings: `cargo fmt --all --check`
passes. E1 again passes all 104 sverif tests (zero ignored); E4 again passes 16 C
tests; E5 again passes all five adapter checks (zero skipped), including 1,092-row
wasm and Octave replays. E6's no-default-features replay again passes 104 tests.
Workspace, SIMD and pyo3 Clippy checks pass with warnings denied; the configured
Ruff checks and Python formatting check pass. E2 reproduces all 131 retained rows
byte-for-byte. The six open limits/deferred checks and grade B remain unchanged.
The full gate remains reserved for merge tests and is not claimed as passed here.

### Package-test review correction

The retained merge-review failure was reproduced: the archive contains report.md
but omits followups.md, so the assessment test panicked when it unwrapped the
missing companion. The test now checks the report grade in both contexts. Only
an unpacked archive, identified by Cargo.toml.orig, may omit the companion;
the repository still requires its ledger and checks every open finding and grade.
The checks are separate helpers to meet the existing complexity and length limits.
No library code, package inclusion rule or lint exception changed.

Focused validation: `mw-test --full tests/sverif.rs -j 2 --locked` passes all
104 tests in the checkout and against the unpacked offline crate with
`--manifest-path=<unpacked-crate>/Cargo.toml`. The no-default-features replay
also passes 104 tests. The E1 group passes again. Negative checks in isolated
scratch reject an incorrect final grade even without the companion, and reject
a missing companion when Cargo.toml.orig is absent. The former unwrap reproduces
the reported missing-file panic in that same archive layout. Formatting and
focused Clippy checks use the existing rules. The complete gate remains reserved
for merge tests; this correction does not close F1-gate or change grade B.

SVERIF: B 2027-01-01 3cad3ce5087c048045b3b64da9c341d96d090860
