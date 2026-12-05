# MATLAB and Octave

## Status

`ricemath.diamond` exposes all 37 numerical functions and `version` through one MEX gateway over the Rust C library. The binding and Octave package are not published. The package requires Octave 8 or later and a MEX built for that host. Building the package also requires Python 3.

## Build with Octave

From the repository root, build the static library and gateway as the gate does on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-diamond-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_diamond_mex.mex
```

In Octave, from the same directory:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_diamond_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-diamond');
```

`build_pkg(out_dir, mex_file)` returns `ricemath-diamond-0.1.0.tar.gz` under the external output directory. It rejects paths inside the checkout, including symbolic links, and cleans its temporary staging folder on success or error. The archive contains the helper, MEX, generated `+ricemath/+diamond` wrappers, `DESCRIPTION`, `INDEX` generated from `python3 -I tools/matlab/gen_mex.py --list`, and both licences (`COPYING` duplicates the MIT licence for Octave). After installation, `pkg load` supplies paths without the checkout. Rebuild the MEX for each OS, architecture and Octave ABI. Uninstall with `pkg('uninstall', '-local', 'ricemath-diamond')`.

## Build with MATLAB

Build the same release C library, then run this in MATLAB from the repository root with a configured Linux C compiler:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_diamond_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_diamond_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adapt library filenames and system libraries on other platforms. The gateway uses the separate-complex API (`-R2017b`). The gate checks Octave only: MATLAB compilation and execution were not run because no licence is available. MATLAB `checkcode` remains an owner step under D54.

## API

Calls accept full, nonsparse real arrays. Any `single` argument selects the `_f32` C export and `single` output; otherwise output is `double`. Integer and logical inputs convert to `double`; dimensions and counts must be integral and in range. The table names f64 exports; every numerical export also has an `_f32` form. `version()` returns text.

`d`, `d_in`, `d_out` are dimensions up to 16; Choi matrices require `d_in*d_out <= 16`. `n` counts qubits (1 to 4; twirl and PTM use 1 or 2), `copies` is nonnegative, `prior` is the first alternative's probability, and phases are radians. Probability vectors `p`, `q`, coefficients `c` and three-entry PTM diagonals `a`, `b` are real. Other quantities are dimensionless.

Matrix, Kraus and ket buffers are real vectors with interleaved real/imaginary parts: `[1 0 0 0 0 0 3 0]` represents `diag([1 3])`. Native complex arrays are rejected. Matrices are row-major; eigenvectors are columns in row-major storage. Choi indexing is input first (`i*d_out + a`); Kraus buffers hold consecutive `d_out` by `d_in` blocks. Hermitian functions validate then read the lower triangle and real diagonal. See the [C guide](c-api.md) and [specifications](../spec/) for domains and physical assumptions.

Only `depolarizing_diamond`, `dephasing_diamond` and `depolarizing_discrimination` broadcast scalars over equally shaped real arrays, preserving that shape. Other calls accept scalar parameters and vector buffers and return column vectors, including scalar results. Distances use the full diamond norm, with no factor of one half. The table describes `out` contents: bounds are `[lower; upper]`, complex results interleave re/im.

| C export (f64) | MATLAB/Octave call (arguments in order) | Result contents |
|---|---|---|
| `rm_diamond_average_gate_fidelity` | `ricemath.diamond.average_gate_fidelity(d, j)` | average gate fidelity |
| `rm_diamond_choi_from_kraus` | `ricemath.diamond.choi_from_kraus(d_in, d_out, kraus)` | `2*(d_in*d_out)^2` interleaved Choi entries |
| `rm_diamond_choi_of_unitary` | `ricemath.diamond.choi_of_unitary(d, u)` | `2*d^4` interleaved Choi entries |
| `rm_diamond_choi_output_trace` | `ricemath.diamond.choi_output_trace(d_in, d_out, j)` | `2*d_in^2` interleaved output-partial-trace entries |
| `rm_diamond_copies_for_perfect_discrimination` | `ricemath.diamond.copies_for_perfect_discrimination(phases)` | integer copy count, in the selected floating class |
| `rm_diamond_dephasing_diamond` | `ricemath.diamond.dephasing_diamond(d, p, q)` | diamond distance |
| `rm_diamond_depolarizing_diamond` | `ricemath.diamond.depolarizing_diamond(d, p, q)` | diamond distance |
| `rm_diamond_depolarizing_discrimination` | `ricemath.diamond.depolarizing_discrimination(prior, d, p, q)` | success probability |
| `rm_diamond_diamond_bounds` | `ricemath.diamond.diamond_bounds(d_in, d_out, j)` | `lower; upper` norm bounds |
| `rm_diamond_diamond_distance_bounds` | `ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)` | `lower; upper` distance bounds |
| `rm_diamond_diamond_lower_at` | `ricemath.diamond.diamond_lower_at(d_in, d_out, j, sigma)` | lower bound at the reference state |
| `rm_diamond_diamond_lower_product` | `ricemath.diamond.diamond_lower_product(d_in, d_out, j, ket)` | lower bound at the product input |
| `rm_diamond_helstrom_success` | `ricemath.diamond.helstrom_success(d, prior, rho, sigma)` | success probability |
| `rm_diamond_hermitian_eigen` | `ricemath.diamond.hermitian_eigen(d, a)` | `d` ascending eigenvalues, then `2*d*d` interleaved eigenvector entries |
| `rm_diamond_hermitian_eigenvalues` | `ricemath.diamond.hermitian_eigenvalues(d, a)` | `d` ascending eigenvalues |
| `rm_diamond_operator_norm` | `ricemath.diamond.operator_norm(d, a)` | Hermitian operator norm |
| `rm_diamond_pauli_channel_diamond` | `ricemath.diamond.pauli_channel_diamond(n, p, q)` | diamond distance |
| `rm_diamond_pauli_channel_discrimination` | `ricemath.diamond.pauli_channel_discrimination(prior, n, p, q)` | success probability |
| `rm_diamond_pauli_diagonal_diamond` | `ricemath.diamond.pauli_diagonal_diamond(n, c)` | diamond norm |
| `rm_diamond_pauli_transfer_matrix` | `ricemath.diamond.pauli_transfer_matrix(n, j)` | `(4^n)^2` real row-major PTM entries |
| `rm_diamond_pauli_twirl` | `ricemath.diamond.pauli_twirl(n, j)` | `4^n` real Pauli probabilities |
| `rm_diamond_process_fidelity` | `ricemath.diamond.process_fidelity(d, j)` | process fidelity |
| `rm_diamond_psd_sqrt` | `ricemath.diamond.psd_sqrt(d, a)` | `2*d*d` interleaved square-root entries |
| `rm_diamond_qubit_ptm_diamond` | `ricemath.diamond.qubit_ptm_diamond(a, b)` | diamond distance |
| `rm_diamond_qubit_ptm_discrimination` | `ricemath.diamond.qubit_ptm_discrimination(prior, a, b)` | success probability |
| `rm_diamond_schatten_norm` | `ricemath.diamond.schatten_norm(d, a, p)` | Hermitian Schatten p-norm |
| `rm_diamond_state_fidelity` | `ricemath.diamond.state_fidelity(d, rho, sigma)` | state fidelity |
| `rm_diamond_trace_norm` | `ricemath.diamond.trace_norm(d, a)` | Hermitian trace norm |
| `rm_diamond_unitarity` | `ricemath.diamond.unitarity(n, j)` | unitarity |
| `rm_diamond_unitary_diamond_copies_from_phases` | `ricemath.diamond.unitary_diamond_copies_from_phases(phases, copies)` | diamond distance |
| `rm_diamond_unitary_diamond_from_phases` | `ricemath.diamond.unitary_diamond_from_phases(phases)` | diamond distance |
| `rm_diamond_unitary_diamond_qubit` | `ricemath.diamond.unitary_diamond_qubit(u, v)` | diamond distance |
| `rm_diamond_unitary_discrimination_copies_from_phases` | `ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)` | success probability |
| `rm_diamond_unitary_discrimination_from_phases` | `ricemath.diamond.unitary_discrimination_from_phases(prior, phases)` | success probability |
| `rm_diamond_unitary_discrimination_qubit` | `ricemath.diamond.unitary_discrimination_qubit(prior, u, v)` | success probability |
| `rm_diamond_version` | `ricemath.diamond.version()` | version text |
| `rm_diamond_weyl_channel_choi` | `ricemath.diamond.weyl_channel_choi(d, p)` | `2*d^4` interleaved Choi entries |
| `rm_diamond_weyl_channel_diamond` | `ricemath.diamond.weyl_channel_diamond(d, p, q)` | diamond distance |


`out = ricemath.diamond.<name>(...)` raises a C/core failure as `ricemath:diamond:<kind_name>` with the Rust Display message. Kinds include `invalid_input`, `no_value`, `null_pointer`, `panic` and `unknown_error`. Gateway validation uses `invalid_input`.

`[out, err] = ricemath.diamond.<name>(...)` returns `[]` and an error detail struct on C/core failure; success returns `out` and `err = []`. Detail fields are `status`, `code` (same encoded C status), `kind_name`, `set`, `field`, `reason`, `message`. `field` names the core argument; the status encodes kind and C parameter position (see the C guide). Optional `expected`, `found`, `index` (`uint64`), `expected_value`, `found_value` (`double`) appear only for `set` bits 1, 2, 4, 8, 16 respectively. Gateway conversion and shape errors throw in both forms. A failing broadcast returns no partial result. The second output is always error detail; `hermitian_eigen` packs eigenvalues and eigenvectors together in `out`.

## Bits

The gateway delegates all numerical work to C exports calling Rust. Copying preserves f64 bits; f32 values round through binary32, including integer counts beyond its exact range. Transcendentals use the core's `libm`. Tests replay every generated fixture against Rust-runner bits in both precisions, including failure codes and details. Printed decimals are for display; compare bits with `typecast`. Fixtures are never hand edited.

## Lint and tests

`nice -n 10 tools/gate.sh` runs the offline gate and ends with `GATE GREEN` on success. MATLAB checks include `python3 -I tools/matlab/gen_mex.py --check`, `mh_style`, `mh_lint`, `mh_metric --ci`, gateway C compiler warnings and available C analysis tools, MEX compilation, and fixture replay. Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>` on the smallest justified item.

After building the MEX, repeat the Octave tests from the repository root:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-diamond-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_DIAMOND_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_docs.m` checks script equality, exact output, API coverage, and a deliberate output mismatch that must name its line. `test_pkg.m` builds, installs and loads the archive in a child Octave process with temporary prefixes and package lists, removes checkout paths, calls a function, uninstalls, and checks the binding source tree stayed unchanged. `onCleanup` removes temporary folders. Both new tests run in under one minute.

## Example

Run [matlab/examples/example.m](../matlab/examples/example.m) after the `addpath` above:

```matlab
% EXAMPLE  Typical calls and the two-output error form of ricemath.diamond.
% Copyright (c) 2026 Kevin J. Rice

phases = ricemath.diamond.unitary_diamond_from_phases([0 pi / 4]);
fprintf('phases: %.12g\n', phases);
noise = ricemath.diamond.depolarizing_diamond(2, 0.1, 0.3);
fprintf('depolarizing: %.12g\n', noise);
a = [1 0 0 0 0 0 3 0];
values = ricemath.diamond.hermitian_eigenvalues(2, a);
fprintf('eigenvalues: %.12g %.12g\n', values);
norm = ricemath.diamond.trace_norm(2, a);
fprintf('trace norm: %.12g\n', norm);
noise32 = ricemath.diamond.depolarizing_discrimination(single(0.5), 2, 0.1, 0.3);
fprintf('single success: %.12g\n', noise32);
[unused, err] = ricemath.diamond.depolarizing_diamond(0, 0.1, 0.3);
fprintf('error: %.12g %s field=%s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
phases: 0.76536686473
depolarizing: 0.3
eigenvalues: 1 3
trace norm: 4
single success: 0.574999988079
error: 257 invalid_input field=d
```
