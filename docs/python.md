# Python

## Status

`python/pyrmathdiamond/` is a Python package over the Rust crate. Its PyPI
name and import name are `pyrmathdiamond`. It has two layers with the same public
names, signatures and error classes: the compiled pyo3 module
`pyrmathdiamond._native_pyo3` (package `python/pyo3/`) and a ctypes layer over the C
library. `import pyrmathdiamond` uses the compiled module when it is present and the
ctypes layer otherwise. The platform wheels hold the compiled pyo3 module, so an
installed wheel uses `pyrmathdiamond._native_pyo3`. The package has no runtime
dependency; the checkout tests use pytest. It exposes all 37 numerical
functions in both f64 and f32 forms.

## Install

```sh
pip install pyrmathdiamond
```

```python
import pyrmathdiamond
```

The package needs CPython 3.11 or later. The wheel platforms are:

- Linux x86_64 and aarch64, for manylinux and musllinux.
- macOS x86_64 and arm64.
- Windows x86-64.

To build a wheel from source, install Rust and maturin. Then run this command
from the repository root:

```sh
cd python && maturin build --release --locked -o ../target/wheels
```

The command writes the wheel to `target/wheels/`. Install that file with `pip`.

Each wheel is `cp311-abi3-<platform>`. maturin builds the pyo3 package
`python/pyo3/` with the stable ABI of CPython 3.11. Thus one wheel for each
platform fits every CPython 3.11 or later. `python/pyproject.toml` sets
`bindings = "pyo3"` and `module-name = "pyrmathdiamond._native_pyo3"`.
The wheel holds the compiled module `pyrmathdiamond/_native_pyo3.abi3.so`
(`.pyd` on Windows) and the Python files of the ctypes layer. It does not hold
the C library. To use the ctypes layer, set `RICEMATH_DIAMOND_LIB` (see Setup).

`.github/workflows/wheels.yml` builds the wheels with maturin-action. It runs
the replay test through the pyo3 module on each platform, but not on musllinux.
`tools/gate.sh` builds the wheel and installs it in a new virtual environment.
It checks that `import pyrmathdiamond` uses `pyrmathdiamond._native_pyo3`. Then
it runs the fixture replay through that module.

## Why ctypes

`ctypes` calls the existing C exports without a Python extension build or another
runtime dependency. The Rust crate supplies every numerical calculation.
The Python layer converts sequences, owns call buffers, copies outputs back, and
raises exceptions from the C status and error detail. A checkout without a built
pyo3 module uses this layer; the wheels use the compiled module.

## Call overhead: ctypes and pyo3

Both layers call the same Rust code; they differ in the cost of one call (argument
conversion, buffers, and the foreign call). The pyo3 module converts arguments in
Rust and does not build ctypes buffers, so a small call is faster. Measured on one
x86_64 Linux host (CPython 3.12, release builds, `timeit`, best of 5 runs of
100000 calls each):

| Call | ctypes | pyo3 |
| --- | --- | --- |
| `depolarizing_diamond(2, 0.1, 0.2)` | 8.63 µs | 2.44 µs |
| `trace_norm(2, <2 x 2 complex list>)` | 15.74 µs | 7.72 µs |

The numbers depend on the host. For large matrices, the computation time is
much larger than the call overhead, and the two layers are close.

## Setup

From the repository root, build the shared C library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-diamond-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable. By default it loads the shared
library from this checkout's `target/release/`: `libricemath_diamond_capi.so` on
Linux, `libricemath_diamond_capi.dylib` on macOS, or
`ricemath_diamond_capi.dll` on Windows. To select a different library, also set
`RICEMATH_DIAMOND_LIB` to its full path before importing the package. The loader
tries that path first, then `_lib/` next to `_native.py` (an installed wheel),
then the checkout release path. The environment variable
selects the native library; it does not replace `PYTHONPATH`.

## API

Unsuffixed functions call f64 C exports. Each `_f32` function calls the matching
`_f32` C export, rounds inputs to binary32, and returns binary32 results represented
as Python `float` or `complex` values. C names below use their full prefix.
Dimensions and counts are Python integers. Real inputs are sequences of numbers;
complex inputs are sequences convertible to Python `complex`.

The Python argument order follows the C header after removing pointer lengths,
the final error detail, and single-value output pointers. Array outputs remain
explicit writable lists: each is filled and returned. Extra entries retain their
input values. For example, `hermitian_eigenvalues(d, a, values)` returns `values`,
while `hermitian_eigen(d, a, values, vectors)` returns `(values, vectors)`.
Scalar functions return `float`, except `copies_for_perfect_discrimination`,
which returns `int`. Bounds functions return `DiamondBounds`.

Matrices are flat row-major lists. Eigenvectors are columns. The Choi convention
is input first, with index `i*d_out + a`; `d_in*d_out <= 16`. Kraus operators
are consecutive `d_out` by `d_in` blocks. The [C guide](c-api.md) gives lengths,
physical assumptions and validation rules. The [Rust specifications](../spec/)
give each function's domain and numerical method. The full diamond norm has no
factor of one half.

| Python names | C functions | Result |
|---|---|---|
| `pauli_diagonal_diamond`, `pauli_diagonal_diamond_f32` | `rm_diamond_pauli_diagonal_diamond`, `rm_diamond_pauli_diagonal_diamond_f32` | `float`, norm |
| `pauli_channel_diamond`, `pauli_channel_diamond_f32` | `rm_diamond_pauli_channel_diamond`, `rm_diamond_pauli_channel_diamond_f32` | `float`, distance |
| `qubit_ptm_diamond`, `qubit_ptm_diamond_f32` | `rm_diamond_qubit_ptm_diamond`, `rm_diamond_qubit_ptm_diamond_f32` | `float`, distance |
| `depolarizing_diamond`, `depolarizing_diamond_f32` | `rm_diamond_depolarizing_diamond`, `rm_diamond_depolarizing_diamond_f32` | `float`, distance |
| `unitary_diamond_from_phases`, `unitary_diamond_from_phases_f32` | `rm_diamond_unitary_diamond_from_phases`, `rm_diamond_unitary_diamond_from_phases_f32` | `float`, distance |
| `unitary_diamond_qubit`, `unitary_diamond_qubit_f32` | `rm_diamond_unitary_diamond_qubit`, `rm_diamond_unitary_diamond_qubit_f32` | `float`, distance |
| `unitary_discrimination_from_phases`, `unitary_discrimination_from_phases_f32` | `rm_diamond_unitary_discrimination_from_phases`, `rm_diamond_unitary_discrimination_from_phases_f32` | `float`, success probability |
| `unitary_discrimination_qubit`, `unitary_discrimination_qubit_f32` | `rm_diamond_unitary_discrimination_qubit`, `rm_diamond_unitary_discrimination_qubit_f32` | `float`, success probability |
| `hermitian_eigenvalues`, `hermitian_eigenvalues_f32` | `rm_diamond_hermitian_eigenvalues`, `rm_diamond_hermitian_eigenvalues_f32` | `list[float]`, ascending eigenvalues |
| `hermitian_eigen`, `hermitian_eigen_f32` | `rm_diamond_hermitian_eigen`, `rm_diamond_hermitian_eigen_f32` | `(list[float], list[complex])`, eigenvalues and vectors |
| `psd_sqrt`, `psd_sqrt_f32` | `rm_diamond_psd_sqrt`, `rm_diamond_psd_sqrt_f32` | `list[complex]`, matrix square root |
| `trace_norm`, `trace_norm_f32` | `rm_diamond_trace_norm`, `rm_diamond_trace_norm_f32` | `float`, trace norm |
| `operator_norm`, `operator_norm_f32` | `rm_diamond_operator_norm`, `rm_diamond_operator_norm_f32` | `float`, operator norm |
| `helstrom_success`, `helstrom_success_f32` | `rm_diamond_helstrom_success`, `rm_diamond_helstrom_success_f32` | `float`, success probability |
| `choi_from_kraus`, `choi_from_kraus_f32` | `rm_diamond_choi_from_kraus`, `rm_diamond_choi_from_kraus_f32` | `list[complex]`, Choi matrix |
| `choi_of_unitary`, `choi_of_unitary_f32` | `rm_diamond_choi_of_unitary`, `rm_diamond_choi_of_unitary_f32` | `list[complex]`, Choi matrix |
| `choi_output_trace`, `choi_output_trace_f32` | `rm_diamond_choi_output_trace`, `rm_diamond_choi_output_trace_f32` | `list[complex]`, partial trace |
| `diamond_bounds`, `diamond_bounds_f32` | `rm_diamond_diamond_bounds`, `rm_diamond_diamond_bounds_f32` | `DiamondBounds`, norm bounds |
| `diamond_distance_bounds`, `diamond_distance_bounds_f32` | `rm_diamond_diamond_distance_bounds`, `rm_diamond_diamond_distance_bounds_f32` | `DiamondBounds`, distance bounds |
| `diamond_lower_at`, `diamond_lower_at_f32` | `rm_diamond_diamond_lower_at`, `rm_diamond_diamond_lower_at_f32` | `float`, reference-state lower bound |
| `diamond_lower_product`, `diamond_lower_product_f32` | `rm_diamond_diamond_lower_product`, `rm_diamond_diamond_lower_product_f32` | `float`, product-input lower bound |
| `pauli_twirl`, `pauli_twirl_f32` | `rm_diamond_pauli_twirl`, `rm_diamond_pauli_twirl_f32` | `list[float]`, Pauli probabilities |
| `average_gate_fidelity`, `average_gate_fidelity_f32` | `rm_diamond_average_gate_fidelity`, `rm_diamond_average_gate_fidelity_f32` | `float`, average fidelity |
| `schatten_norm`, `schatten_norm_f32` | `rm_diamond_schatten_norm`, `rm_diamond_schatten_norm_f32` | `float`, Schatten p-norm |
| `state_fidelity`, `state_fidelity_f32` | `rm_diamond_state_fidelity`, `rm_diamond_state_fidelity_f32` | `float`, state fidelity |
| `weyl_channel_diamond`, `weyl_channel_diamond_f32` | `rm_diamond_weyl_channel_diamond`, `rm_diamond_weyl_channel_diamond_f32` | `float`, distance |
| `dephasing_diamond`, `dephasing_diamond_f32` | `rm_diamond_dephasing_diamond`, `rm_diamond_dephasing_diamond_f32` | `float`, distance |
| `weyl_channel_choi`, `weyl_channel_choi_f32` | `rm_diamond_weyl_channel_choi`, `rm_diamond_weyl_channel_choi_f32` | `list[complex]`, Choi matrix |
| `pauli_transfer_matrix`, `pauli_transfer_matrix_f32` | `rm_diamond_pauli_transfer_matrix`, `rm_diamond_pauli_transfer_matrix_f32` | `list[float]`, transfer matrix |
| `process_fidelity`, `process_fidelity_f32` | `rm_diamond_process_fidelity`, `rm_diamond_process_fidelity_f32` | `float`, process fidelity |
| `unitarity`, `unitarity_f32` | `rm_diamond_unitarity`, `rm_diamond_unitarity_f32` | `float`, unitarity |
| `unitary_diamond_copies_from_phases`, `unitary_diamond_copies_from_phases_f32` | `rm_diamond_unitary_diamond_copies_from_phases`, `rm_diamond_unitary_diamond_copies_from_phases_f32` | `float`, distance for a copy count |
| `unitary_discrimination_copies_from_phases`, `unitary_discrimination_copies_from_phases_f32` | `rm_diamond_unitary_discrimination_copies_from_phases`, `rm_diamond_unitary_discrimination_copies_from_phases_f32` | `float`, success probability for a copy count |
| `copies_for_perfect_discrimination`, `copies_for_perfect_discrimination_f32` | `rm_diamond_copies_for_perfect_discrimination`, `rm_diamond_copies_for_perfect_discrimination_f32` | `int`, required copies |
| `pauli_channel_discrimination`, `pauli_channel_discrimination_f32` | `rm_diamond_pauli_channel_discrimination`, `rm_diamond_pauli_channel_discrimination_f32` | `float`, success probability |
| `depolarizing_discrimination`, `depolarizing_discrimination_f32` | `rm_diamond_depolarizing_discrimination`, `rm_diamond_depolarizing_discrimination_f32` | `float`, success probability |
| `qubit_ptm_discrimination`, `qubit_ptm_discrimination_f32` | `rm_diamond_qubit_ptm_discrimination`, `rm_diamond_qubit_ptm_discrimination_f32` | `float`, success probability |
| `DiamondBounds` | `rm_diamond_bounds`, `rm_diamond_bounds_f32` | Frozen dataclass with `lower`, `upper`: `float` |
| `ErrorKind` | C error kind codes | `IntEnum`: INVALID_INPUT=1, NO_VALUE=2, NULL_POINTER=3, PANIC=4, UNKNOWN_ERROR=5 |
| `DiamondError` | `rm_diamond_error_detail` | Base exception with copied error fields described below |
| `InvalidInputError` | Kind 1 | Also a `ValueError` |
| `NoValueError` | Kind 2 | Also an `ArithmeticError` |
| `NullPointerError` | Kind 3 | A required C pointer was null |
| `PanicError` | Kind 4 | A native panic was caught |
| `UnknownError` | Kind 5 or unknown | Unrecognized error |
| `LibraryNotFoundError` | Library loading | An `OSError` when no shared library loads |
| `check` | Status and error detail | `check(code, detail)` returns `None` for zero, otherwise raises the matching exception |
| `__version__` | `rm_diamond_version` | `str`, native library version |

Every `DiamondError` has `status` (encoded C integer), `kind` (low byte),
`kind_name` (text), `position` (zero-based C argument position or `None`),
`name` (core field), and `reason` (text). Optional fields `expected`, `found`,
`index`, `expected_value`, and `found_value` are numbers when present and `None`
otherwise. `check` accepts the ctypes detail struct described by the binding's
native layer; ordinary callers use the numerical functions and catch exceptions.
Python conversion or signature errors can also raise standard exceptions such
as `TypeError`, `ValueError`, and `OverflowError` before a C call occurs.

## Threads

The C library has no state between calls. Each Python call creates its own native
input and output buffers and error detail struct. `ctypes.CDLL` releases the GIL
during the C call. Independent calls can therefore execute concurrently.
Use separate writable output lists for calls in progress; sharing a list while
another thread mutates it does not provide a coherent input or output snapshot.

`python/tests/test_threads.py::test_threads_equal_serial_bits_and_errors` uses
`ThreadPoolExecutor(max_workers=8)` to replay every native transcript row four
times, in f64 and f32, against serial result bits and copied error fields. It
includes invalid inputs and requires completion within 20 seconds.

## Equal bits

The binding does no numerical computation. It calls the same C exports as the
C API, which call the Rust core. `python/tests/test_replay.py` compares every
result bit, encoded status and error name with the native fixture transcript
named by `RICEMATH_DIAMOND_RESULTS`. That transcript is produced by the native
`fixture_results` example; it is not a logfile. It includes both precisions.
Bit equality applies to the same converted inputs and precision, not between
f32 and f64. Python `float` holds an f32 result exactly after conversion to f64.

To run the Python tests from the checkout after building the C library:

```sh
mkdir -p target/python
cargo run --offline --locked -j 2 --quiet -p ricemath-diamond-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_DIAMOND_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
```

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
command above. It compares the identity and T channels using the same inputs
and output formats as [the C example](../capi/examples/example.c). The script
imports only `sys` and the package; its T-matrix constants are the binary64
values used by the C example.

`python/tests/test_example.py::test_example_matches_python_and_c_documents`
runs the script in a subprocess, checks this nonempty block, and checks it
against the C guide block. `test_guide_sections_and_api_cover_all_exports`
checks the sections and every name in `__all__` against the API table.

<!-- expected output of python/examples/example.py -->
```text
phases: 0.76536686473018
qubit: 0.765366864730179
bounds: 0.765366864730179 0.765366864730179
depolarizing: 0.3
eigenvalues: 1 3
f32 phases: 0.765367
error: 257 kind=1 invalid_input position=0 field=d
```
