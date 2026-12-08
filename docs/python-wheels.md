# pyrmathdiamond wheels

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds these wheels with maturin.

| Operating system | CPU | Wheel platform tag | ABI tag | Tested in the workflow |
| --- | --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `manylinux*_x86_64` | `cp311-abi3` | yes |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | no |
| Linux (glibc) | aarch64 | `manylinux*_aarch64` | `cp311-abi3` | yes |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | no |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` | yes |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` | yes |
| Windows | x86-64 | `win_amd64` | `cp311-abi3` | yes |

One `cp311-abi3` wheel fits CPython 3.11 and later.

## Minimum system versions

- macOS: the workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`.
- musllinux: the workflow selects `musllinux_1_2`.
- manylinux: the workflow sets `manylinux: auto`. It does not set a minimum glibc version.

## What is inside a wheel

- The compiled pyo3 module `pyrmathdiamond/_native_pyo3.abi3.so` (`.pyd` on Windows). It contains the Rust code.
- The Python files of the package, which include the `ctypes` layer.
- The type marker `py.typed` and the type stub `__init__.pyi`.

A wheel does not contain the C library.
An installed wheel uses the compiled module.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow does not build a source distribution.
It uploads wheels only.
To build from source, read the [install guide](python-install.md).

## How a release is made

1. A person pushes the tag `py-v<version>`.
2. The `wheels` jobs build the wheels.
3. The `publish` job compares the tag with the version in `python/pyproject.toml`.
4. The `publish` job uploads the wheels with PyPI trusted publishing. It uses no token.

The [release guide](python-release.md) gives the steps.
