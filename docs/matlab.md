# MATLAB and Octave

## Status

The `ricemath.diamond` functions call the Rust core through the C library and one
MEX gateway. All 37 numerical functions and `version` are available. The binding
and the Octave package are not published. No File Exchange upload is provided.
The runtime package needs Octave 8 or later and a MEX built for that host; the
builder also needs Python 3 to enumerate the generated wrappers.

## Build with Octave

Run these commands from the repository root. They match the gate's static-library
and MEX build on Linux; the gateway contains no numerical formulas.

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-diamond-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_diamond_mex.mex
```

In Octave, from that same directory:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_diamond_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-diamond');
```

`build_pkg(out_dir, mex_file)` stages the package under the external `out_dir` and
returns `ricemath-diamond-0.1.0.tar.gz` there. It rejects output paths within the
checkout, including paths through existing symbolic links. Its temporary staging
folder is removed on success or error. The archive holds the helper, gateway,
generated `+ricemath/+diamond` wrappers, `DESCRIPTION`, an `INDEX` enumerated by
`python3 -I tools/matlab/gen_mex.py --list`, and both licence files. `COPYING` is
also a copy of the MIT licence for the Octave package manager. `pkg load` supplies
the paths; checkout paths are unnecessary after installation. An installed MEX
is specific to its operating system, architecture and Octave ABI. Rebuild on each
host. Uninstall with `pkg('uninstall', '-local', 'ricemath-diamond')`.

## Build with MATLAB

First build the same release C library. From MATLAB in the repository root, on
Linux with a configured C compiler:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_diamond_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_diamond_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adapt the library filename and system link libraries for other platforms. The
separate-complex API (`-R2017b`) matches this gateway. The gate runs Octave only;
MATLAB compilation and execution have not been checked because no MATLAB licence
is available. As design decision D54 requires, MATLAB `checkcode` is an owner step,
not a substitute for the Octave and miss_hit gate checks.

## API

Each call below accepts ordinary real `double` arrays. Any `single` argument
selects the corresponding `_f32` C export and a `single` result, including integer
counts represented in the output. Otherwise the C export is f64 and the result
is `double`. Integers and logical inputs are converted to `double`; dimensions
and counts must have integral values in range. `version()` returns a character
vector. The C names in the table show f64; every numerical row also maps to that
name with `_f32` appended. No `_f32` MATLAB function name is needed.

Argument notation: `d`, `d_in`, `d_out` are dimensions, at most 16; `n` is the
number of qubits (1 to 4); `copies` is a nonnegative integer count; `prior` is the
probability of the first alternative; phases are in radians. All other values
are dimensionless. Probability vectors `p`, `q`, coefficients `c`, and PTM
diagonals `a`, `b` are real vectors; PTM diagonals have three entries. Matrix,
Kraus and ket arguments use **real vectors of interleaved real/imaginary parts**,
e.g. `[1 0 0 0 0 0 3 0]` is `diag([1 3])`. Native complex arrays are rejected.
Matrices are row-major, eigenvectors are columns stored in a row-major matrix.
Choi entries use input first (`i*d_out + a`), with `d_in*d_out <= 16`. Kraus
operators are consecutive `d_out` by `d_in` blocks. Hermitian functions use the
lower triangle and real diagonal after validation. See the [C guide](c-api.md)
and [specifications](../spec/) for domains, lengths and physical assumptions.

Only `depolarizing_diamond`, `dephasing_diamond` and
`depolarizing_discrimination` broadcast scalars over equally shaped real arrays.
Their output has the common array shape. Other numerical calls take scalar
parameters and row or column vector buffers and return a column vector, even
for a single number. They do not broadcast matrix slices. Full, nonsparse arrays
are required. The norm and distances use the full diamond norm, without a factor
of one half.

The result column below describes the contents of `out`, not struct fields:
bounds are `[lower; upper]`, and complex results are interleaved re/im.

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
| `rm_diamond_helstrom_success` | `ricemath.diamond.helstrom_success(d, prior, rho, sigma)` | diamond distance |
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

Use `out = ricemath.diamond.<name>(...)` to raise a C/core error with identifier
`ricemath:diamond:<kind_name>` and Rust Display message. For example, invalid
input has `ricemath:diamond:invalid_input`, while no available result has
`ricemath:diamond:no_value`. Other C kinds are `null_pointer`, `panic` and
`unknown_error`; gateway input errors use `invalid_input`.

Use `[out, err] = ricemath.diamond.<name>(...)` to receive a C/core failure:
`out` and `err` are respectively `[]` and a detail struct. On success `err` is
`[]`. Its fields are `status`, `code` (the same encoded C status), `kind_name`,
`set`, `field`, `reason`, and `message`. `field` names the core argument;
`message` gives the Rust Display text. The status encodes kind and C parameter
position as described in the C guide. Optional `expected`, `found`, `index`
(`uint64`), `expected_value`, `found_value` (`double`) are present only when
their `set` bits 1, 2, 4, 8, 16 are set. Absent numeric fields are omitted.
Argument conversion and gateway shape errors still throw in either output form;
the two-output form returns details for failures reported by the C library.
If one broadcast element fails, the entire call returns an error without partial
results. The second output is an error detail, never a second numerical result:
`hermitian_eigen` packs both eigenvalues and eigenvectors in `out`.

## Bits

The gateway delegates numerical work to the C exports, which call the Rust core.
Interleaving and copying preserve f64 bits; f32 inputs and outputs round through
binary32. Integer counts in a single result can round beyond binary32's exact
integer range. Transcendentals use the core's `libm` implementation. Tests replay
every generated fixture result against the Rust-runner bit patterns for both
precisions, including codes and detail fields on failures. Printed decimal text
is for display; use `typecast` to compare bits. No fixture values are hand edited.

## Lint and tests

Run `nice -n 10 tools/gate.sh` for the complete offline gate; success ends in
`GATE GREEN`. The MATLAB steps check generated files with
`python3 -I tools/matlab/gen_mex.py --check`, run `mh_style`, `mh_lint` and
`mh_metric --ci` over `matlab/`, lint the gateway C with the configured compiler
warnings and available C analysis tools, build the MEX, and replay Rust results.
Lint exceptions require `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>` on the smallest justified item.

To repeat just the Octave suite after building the MEX:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-diamond-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_DIAMOND_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs the `%!test` blocks in every `test_*.m` file.
`test_docs.m` compares this example's code and exact output with the script,
reports the first differing line, checks a deliberately changed output line,
and requires every generated function in this API table. `test_pkg.m` builds,
installs and loads the tarball in a child Octave process with temporary package
prefixes and package lists, removes checkout paths, makes a numerical call, and
uninstalls it. `onCleanup` removes temporary folders; the test checks that the
binding source tree did not change. Both new tests run in under one minute.

## Example

The checked script is [matlab/examples/example.m](../matlab/examples/example.m).
Run it after `addpath` as above:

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
