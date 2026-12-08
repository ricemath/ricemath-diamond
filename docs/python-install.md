# Install pyrmathdiamond

## Install with pip

```sh
pip install pyrmathdiamond
```

## Python version

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`.
It uses the stable ABI, so one wheel for each platform fits CPython 3.11 and later.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathdiamond
```

On Windows, in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathdiamond
```

## Check the installation

This command imports the package and calls one function.
The phases are in radians.

```sh
python -c "import math, pyrmathdiamond as d; print(f'{d.unitary_diamond_from_phases([0.0, math.pi / 4]):.12f}')"
```

The output is:

```text
0.765366864730
```

The same check as a Python program:

```python
import math

import pyrmathdiamond as diamond

distance = diamond.unitary_diamond_from_phases([0.0, math.pi / 4])
assert f"{distance:.12f}" == "0.765366864730"
```

## Build from source

Build from source when no wheel matches your platform.
The release workflow makes no source distribution, so you need a copy of the repository.

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
```

1. Install Rust. The file `rust-toolchain.toml` selects the `stable` channel.
2. Use Rust 1.85 or later.
3. Install maturin, version 1.8 or later and earlier than 2.
4. Run this build command from the repository root.

```sh
(cd python && CARGO_BUILD_JOBS=2 maturin build --release --offline --locked -o ../target/wheels)
```

The `--offline` option needs the Rust dependencies on your computer.
If they are not there, remove `--offline`.
The command writes the wheel to `target/wheels/`.
Install that file with `pip`.

In PowerShell, use this command:

```powershell
cd python
maturin build --release --locked -o ../target/wheels
```

## Use a self-built C library

The package has a second layer that uses `ctypes` and the C library.
The package uses this layer only when the compiled module is not present.
A wheel has the compiled module, so this section applies to a copy of the repository.

1. Build the C library from the repository root.

```sh
cargo build --locked --release -p ricemath-diamond-capi
```

2. Set `PYTHONPATH` to the `python` directory.
3. Set `RICEMATH_DIAMOND_LIB` to the full path of the library.

On Linux, for example:

```sh
export PYTHONPATH="$PWD/python"
export RICEMATH_DIAMOND_LIB="$PWD/target/release/libricemath_diamond_capi.so"
```

The file name is `libricemath_diamond_capi.dylib` on macOS and `ricemath_diamond_capi.dll` on Windows.
If you do not set the variable, the package searches `_lib/` in the package directory.
Then it searches `target/release/` of the repository.
If you set the variable to a file that does not exist, the package searches no other place.

## Error when no library is found

The import raises `pyrmathdiamond.LibraryNotFoundError`, which is an `OSError`.
The message has this form:

```text
library not found: RICEMATH_DIAMOND_LIB=None; wheel <package>/_lib/<file>; default <repository>/target/release/<file>
```

## Uninstall

```sh
pip uninstall pyrmathdiamond
```
