# Excel XLL add-in

The main Excel page, with every function in plain words, is [docs/excel.md](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md). This page keeps the install steps and the technical text of the XLL.

## Status

The XLL in `excel-xll/` is a native add-in for 64-bit Excel for Windows only.
It is not code-signed (owner decision D55) and it is not published: nothing goes to AppSource, a store
or a release page. Each user function calls the C library `capi/`, which gives the results of the Rust crate.
The XLL adds no numerical implementation of its own.

## Which route

- The Office.js add-in ([docs/excel.md](excel.md)), where it exists: Excel on the web, on Mac and on Windows.
  It needs a web server for its runtime page.
- The XLL: Excel for Windows desktop (64-bit) only. It needs no web server, and it is faster on large sheets
  because each call goes directly into native code.

Both routes register the same names `DIAMOND.<ID>`. Load only one of them in an Excel instance.

## Functions

Arguments are in Excel order. Counts and dimensions are dimensionless integers; `eps` is `2^-52`.
A range is flattened in row-major order. Complex entries are interleaved real and imaginary numbers:
`{1,0,0,0;0,0,1,0}` is the 2 by 2 identity. Choi matrices put the input index first.
Array results spill into adjacent cells. Matrix norms have the units of the matrix;
channel quantities and probabilities are dimensionless. Each UDF is the export `xll_<name>` of the XLL,
and it calls the C function in the last column. All UDFs are registered as thread safe.
The XLL has no enum arguments: integer arguments (dimensions, qubit counts, copies) are numbers that must be
whole; a fraction gives `#NUM!`.

| Excel name / id | Arguments, units and ranges | C function |
| --- | --- | --- |
| `DIAMOND.AVERAGE_GATE_FIDELITY` | `d`: System dimension, integer 1..4.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `rm_diamond_average_gate_fidelity` |
| `DIAMOND.CHOI_FROM_KRAUS` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`kraus`: Dimensionless finite complex operators, nonempty blocks of d_out*d_in entries; row-major range with interleaved real and imaginary numbers. | `rm_diamond_choi_from_kraus` |
| `DIAMOND.CHOI_OF_UNITARY` | `d`: Dimension, integer 1..16 with d*d at most 16.<br>`u`: Dimensionless finite unitary d*d complex entries, row-major range; interleaved real and imaginary numbers, unitarity tolerance 2^-12. | `rm_diamond_choi_of_unitary` |
| `DIAMOND.CHOI_OUTPUT_TRACE` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Dimensionless finite (d_in*d_out)^2 complex entries, input-first row-major range; interleaved real and imaginary numbers, Hermiticity not required. | `rm_diamond_choi_output_trace` |
| `DIAMOND.COPIES_FOR_PERFECT_DISCRIMINATION` | `phases`: Range of 1..16 finite relative eigenphases in radians, any order. | `rm_diamond_copies_for_perfect_discrimination` |
| `DIAMOND.DEPHASING_DIAMOND` | `d`: Dimension, integer 1..16.<br>`p`: Finite dimensionless mixing weight; signed values accepted.<br>`q`: Finite dimensionless mixing weight; signed values accepted. | `rm_diamond_dephasing_diamond` |
| `DIAMOND.DEPOLARIZING_DIAMOND` | `d`: Dimension, integer 1..16.<br>`p`: Finite dimensionless mixing weight; signed values accepted.<br>`q`: Finite dimensionless mixing weight; signed values accepted. | `rm_diamond_depolarizing_diamond` |
| `DIAMOND.DEPOLARIZING_DISCRIMINATION` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`d`: System dimension, integer 1..16.<br>`p`: Dimensionless finite mixing probability in [0,1].<br>`q`: Dimensionless finite mixing probability in [0,1]. | `rm_diamond_depolarizing_discrimination` |
| `DIAMOND.DIAMOND_BOUNDS` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. | `rm_diamond_diamond_bounds` |
| `DIAMOND.DIAMOND_DISTANCE_BOUNDS` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j1`: Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range.<br>`j2`: Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. | `rm_diamond_diamond_distance_bounds` |
| `DIAMOND.DIAMOND_LOWER_AT` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range.<br>`sigma`: Dimensionless d_in^2 finite Hermitian complex entries, interleaved range; trace 1 within 2^-12, eigenvalues at least -8*d_in*eps*max&#124;lambda&#124;. | `rm_diamond_diamond_lower_at` |
| `DIAMOND.DIAMOND_LOWER_PRODUCT` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range.<br>`ket`: Dimensionless d_in finite complex entries, interleaved range; squared norm 1 within 2^-12. | `rm_diamond_diamond_lower_product` |
| `DIAMOND.HELSTROM_SUCCESS` | `d`: Dimension, integer 1..16.<br>`prior`: Dimensionless prior for rho, finite in [0,1].<br>`rho`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range.<br>`sigma`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. | `rm_diamond_helstrom_success` |
| `DIAMOND.HERMITIAN_EIGEN` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. | `rm_diamond_hermitian_eigen` |
| `DIAMOND.HERMITIAN_EIGENVALUES` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major range of interleaved real and imaginary numbers; only the lower triangle and real diagonal are used after validation. | `rm_diamond_hermitian_eigenvalues` |
| `DIAMOND.OPERATOR_NORM` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. | `rm_diamond_operator_norm` |
| `DIAMOND.PAULI_CHANNEL_DIAMOND` | `n`: Qubit count, integer 1..4.<br>`p`: 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Base-4 I,X,Y,Z; first qubit most significant.<br>`q`: 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Same Pauli order as p. | `rm_diamond_pauli_channel_diamond` |
| `DIAMOND.PAULI_CHANNEL_DISCRIMINATION` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`n`: Qubit count, integer 1..4.<br>`p`: Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant.<br>`q`: Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. | `rm_diamond_pauli_channel_discrimination` |
| `DIAMOND.PAULI_DIAGONAL_DIAMOND` | `n`: Qubit count, integer 1..4.<br>`c`: 4^n finite dimensionless signed coefficients, base-4 I,X,Y,Z; first qubit most significant. | `rm_diamond_pauli_diagonal_diamond` |
| `DIAMOND.PAULI_TRANSFER_MATRIX` | `n`: Qubit count, integer 1..2.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `rm_diamond_pauli_transfer_matrix` |
| `DIAMOND.PAULI_TWIRL` | `n`: Qubit count, integer 1..2.<br>`j`: Finite Hermitian 16^n complex entries, input-first interleaved range; trace 2^n for channels. | `rm_diamond_pauli_twirl` |
| `DIAMOND.PROCESS_FIDELITY` | `d`: System dimension, integer 1..4.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `rm_diamond_process_fidelity` |
| `DIAMOND.PSD_SQRT` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. Eigenvalues below -8*d*eps*max&#124;lambda&#124; fail. | `rm_diamond_psd_sqrt` |
| `DIAMOND.QUBIT_PTM_DIAMOND` | `a`: Three finite dimensionless values in X,Y,Z order; positivity is not checked.<br>`b`: Three finite dimensionless values in X,Y,Z order; positivity is not checked. | `rm_diamond_qubit_ptm_diamond` |
| `DIAMOND.QUBIT_PTM_DISCRIMINATION` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`a`: Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed.<br>`b`: Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. | `rm_diamond_qubit_ptm_discrimination` |
| `DIAMOND.SCHATTEN_NORM` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range.<br>`p`: Dimensionless exponent, finite and at least 1. | `rm_diamond_schatten_norm` |
| `DIAMOND.STATE_FIDELITY` | `d`: Dimension, integer 1..16.<br>`rho`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1.<br>`sigma`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. | `rm_diamond_state_fidelity` |
| `DIAMOND.TRACE_NORM` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. | `rm_diamond_trace_norm` |
| `DIAMOND.UNITARITY` | `n`: Qubit count, integer 1..2.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `rm_diamond_unitarity` |
| `DIAMOND.UNITARY_DIAMOND_COPIES_FROM_PHASES` | `phases`: Range of 1..16 finite relative eigenphases in radians, any order.<br>`copies`: Positive integer channel-use count, 1..16777216 (wrapper limit). | `rm_diamond_unitary_diamond_copies_from_phases` |
| `DIAMOND.UNITARY_DIAMOND_FROM_PHASES` | `phases`: Range of 1..16 finite relative eigenphases in radians, any order. | `rm_diamond_unitary_diamond_from_phases` |
| `DIAMOND.UNITARY_DIAMOND_QUBIT` | `u`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.<br>`v`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. | `rm_diamond_unitary_diamond_qubit` |
| `DIAMOND.UNITARY_DISCRIMINATION_COPIES_FROM_PHASES` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`phases`: Range of 1..16 finite relative eigenphases in radians, any order.<br>`copies`: Positive integer channel-use count, 1..16777216 (wrapper limit). | `rm_diamond_unitary_discrimination_copies_from_phases` |
| `DIAMOND.UNITARY_DISCRIMINATION_FROM_PHASES` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`phases`: Range of 1..16 finite relative eigenphases in radians, any order. | `rm_diamond_unitary_discrimination_from_phases` |
| `DIAMOND.UNITARY_DISCRIMINATION_QUBIT` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`u`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.<br>`v`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. | `rm_diamond_unitary_discrimination_qubit` |
| `DIAMOND.WEYL_CHANNEL_CHOI` | `d`: Dimension, integer 1..4.<br>`p`: d*d finite dimensionless weights in [0,1], Weyl index x*d+z. | `rm_diamond_weyl_channel_choi` |
| `DIAMOND.WEYL_CHANNEL_DIAMOND` | `d`: Dimension, integer 1..16.<br>`p`: d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z.<br>`q`: d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. | `rm_diamond_weyl_channel_diamond` |

## Errors

| Condition | Excel cell |
| --- | --- |
| A dimension, qubit count or copy count that is not a whole number in range | `#NUM!` |
| A range of the wrong size, or an odd count of numbers for complex entries | `#NUM!` |
| C error kind 1 `invalid_input` or 2 `no_value` (see [docs/c-api.md](c-api.md)) | `#NUM!` |
| A range cell that is not a number, a range that Excel cannot coerce, or another C error kind | `#VALUE!` |

The XLL gives no hover message; the Office.js add-in gives the field and the reason.

## Build

The gate builds the XLL when `x86_64-w64-mingw32-gcc` and the Rust target `x86_64-pc-windows-gnu` are installed:

1. `cargo build --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-diamond-capi`
   makes the static C library.
2. `x86_64-w64-mingw32-gcc` with the flags of `tools/gate.sh` and `-Werror` links `excel-xll/src/xll.c`
   with that library into `target/xll/ricemath_diamond.xll`, and links the test harness into
   `target/xll/harness.exe`.

Run `tools/gate.sh` to do all steps. There is no signing step and no certificate placeholder in the build.

## Install and unblock

Owner steps (the gate does not install the add-in):

1. Copy `target/xll/ricemath_diamond.xll` to a folder that you trust, for example a folder in your user profile.
2. The add-in is never signed (D55). If the file came from a download, an e-mail or a network share,
   right-click the file, select **Properties**, tick **Unblock** and select **OK**. Do this before you add it.
3. In Excel select **File > Options > Add-ins**, set **Manage** to **Excel Add-ins**, select **Go**,
   then **Browse**, and select the copied file.
4. Windows SmartScreen or Excel can show a warning about an unsigned add-in. Continue only for a file that
   you built or got from a source that you trust. An organization policy can block unsigned add-ins.
5. Enter a formula, for example `=DIAMOND.DEPOLARIZING_DIAMOND(2, 0.1, 0.3)`.

If the Office.js add-in is also loaded, remove one of them, because both register the same names.

## The declarations

`excel-xll/src/xll_abi.h` holds our own declarations of the Excel C API types and constants (`XLOPER12`,
the type codes, the error codes, the callback numbers). They are written from the public Microsoft Excel
C API reference on Microsoft Learn (data types used by Excel, the `xlfRegister` form 1, and calling into
Excel from the DLL or XLL). No Microsoft SDK file is in the tree, and the build fetches none, so the
repository licence covers every file. The header has size and offset checks (`_Static_assert`) that pin
the 64-bit layout of the structures, so a wrong declaration stops the build.
The XLL gets the Excel callback `MdCallBack12` from the host process at `xlAutoOpen`.

## Lint and tests

- gcc: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
  -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion
  -Wvla -fanalyzer -Werror`.
- clang-tidy with `excel-xll/.clang-tidy`, for the target `x86_64-w64-mingw32`.
- cppcheck with `--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1`.
- The harness `target/xll/harness.exe` runs under wine. It is a substitute for the Excel host: it exports
  `MdCallBack12`, loads the XLL, checks each registration, calls every UDF with invalid inputs, replays
  every fixture row through the UDFs with equal bits, and checks this document (`excel-xll/tests/docs.c`):
  the document must name every registered id and the example below must equal the XLL output.
- The wine prefix is `target/xll/wine` (`WINEPREFIX`), so the run does not use or change your own prefix.
  `WINEDEBUG=-all` stops the wine log. The DLL overrides `WINEDLLOVERRIDES="mscoree,mshtml="` stop the Mono
  and Gecko install prompts in a new prefix: in this syntax a comma-separated list of DLL names followed by
  `=` and an empty mode disables those DLLs.
- Exceptions: the code has no C++ and no structured exception handling (`__try`/`__except`).
  The UDFs return an Excel error value and never raise an exception into Excel.

When a tool is missing, the gate step prints `SKIPPED:` and the name of the tool.

## Example

The harness prints these results of three UDFs of different modules (norms, pauli, unitary) and one
`#NUM!` case (a dimension that is not whole), with 12 significant digits:

<!-- expected output of the XLL harness example -->
```text
=DIAMOND.TRACE_NORM(2, {1,0,2,0,2,0,-1,0}) -> 4.472135955
=DIAMOND.DEPOLARIZING_DIAMOND(2, 0.1, 0.3) -> 0.3
=DIAMOND.UNITARY_DIAMOND_FROM_PHASES({0,0.5,1.5}) -> 1.36327752005
=DIAMOND.TRACE_NORM(1.5, {1,0,2,0,2,0,-1,0}) -> #NUM!
```
