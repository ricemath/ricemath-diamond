# pyrmathdiamond: notes for Python users

These notes tell you where the package acts in a way that is special to Python.
The [Python guide](python.md) lists each function.

## Number types

A name without a suffix calculates in `f64`.
A name with the suffix `_f32` rounds the inputs to binary32 and calculates in `f32`.
Both forms return Python `float` or `complex` values.

```python
import pyrmathdiamond as diamond

assert type(diamond.depolarizing_diamond(2, 0, 1)) is float
assert type(diamond.depolarizing_diamond_f32(2, 0.1, 0.2)) is float
```

## Dimensions and counts

The package applies `int()` to a dimension or a count, so it removes a fraction.
Give an `int` to prevent a silent change.
A copy count outside the range of `uint32_t` raises `OverflowError`.

## Input sequences

Give a flat sequence that has a length, such as a `list`, a `tuple`, an `array.array` or a `memoryview`.
The package applies `float()` to each real item and `complex()` to each complex item.
A matrix is a flat sequence in row-major order.

```python
from array import array

import pyrmathdiamond as diamond

phases = [0.0, 0.5]
expected = diamond.unitary_diamond_from_phases(phases)
for form in (tuple(phases), array("d", phases), memoryview(array("d", phases))):
    assert diamond.unitary_diamond_from_phases(form) == expected
```

## Output lists

For an array result, you supply a writable list of numbers.
The function fills the list and returns the same object.
Two array results come back as a tuple of your two lists.
A calculation that raises `DiamondError` does not change the list.

```python
import pyrmathdiamond as diamond

values = [0.0, 0.0]
result = diamond.hermitian_eigenvalues(2, [2, 1j, -1j, 2], values)
assert result is values
```

## NaN and infinity

The calculations reject a NaN or infinite input with `InvalidInputError`.

```python
import math

import pyrmathdiamond as diamond

try:
    diamond.unitary_diamond_from_phases([0.0, math.nan])
except diamond.InvalidInputError as error:
    assert error.name == "phases"
else:
    raise AssertionError
```

## Exceptions

Each failed calculation raises a subclass of `DiamondError`.

| Class | C status kind | Rust error | Also a |
| --- | --- | --- | --- |
| `InvalidInputError` | 1 | `Error::InvalidInput` | `ValueError` |
| `NoValueError` | 2 | `Error::NoValue` | `ArithmeticError` |
| `NullPointerError` | 3 | none | |
| `PanicError` | 4 | none | |
| `UnknownError` | 5 or other | other variant | |

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The kind is the low byte of `status`.
`LibraryNotFoundError` is an `OSError` and is not a `DiamondError`.
A wrong argument type or count can raise `TypeError` or `ValueError` before the calculation.

```python
import pyrmathdiamond as diamond

try:
    diamond.trace_norm(0, [])
except ValueError as error:
    assert isinstance(error, diamond.InvalidInputError)
    assert (error.name, error.kind, error.position) == ("d", 1, 0)
else:
    raise AssertionError
```

## Keyword arguments and defaults

You can give each argument by position or by name.
No argument has a default value.

## Threads and the GIL

The compiled module releases the GIL while it calculates.
It holds the GIL while it converts arguments and results.
The `ctypes` layer releases the GIL during each C call.
Give each thread its own output list.

```python
from concurrent.futures import ThreadPoolExecutor

import pyrmathdiamond as diamond

with ThreadPoolExecutor(max_workers=4) as pool:
    results = list(pool.map(diamond.unitary_diamond_from_phases, [[0.0, 0.5]] * 8))
assert len(set(results)) == 1
```

## Compiled module or ctypes layer

The package uses the compiled pyo3 module `pyrmathdiamond._native_pyo3` when it can import it.
If not, it uses the `ctypes` layer over the C library.
An installed wheel uses the compiled module.
Both layers have the same function names, parameter names and error classes.
This program shows the layer in use:

```python
import pyrmathdiamond

print(pyrmathdiamond._impl.__name__)
```

The name `_impl` is private, so use it only for a check.

## Differences from the Rust API

- Rust selects the float type with a generic parameter. Python uses the `_f32` suffix.
- Rust returns `Result`. Python raises an exception.
- You give no length arguments. The package takes each length from the sequence.
- Complex values are Python `complex` values.
- The bounds functions return `DiamondBounds`, a frozen dataclass with `lower` and `upper`.
- `copies_for_perfect_discrimination` returns an `int`.
- The package does not export the constant `MAX_DIM`.

Phases are in radians.
The diamond norm has no factor of one half.

## Version and function table

`__version__` is the version of the native code.
The dictionary `FUNCTIONS` maps each function name to its function.

## Source package and free-threaded Python

The source package is made with `maturin sdist`; it holds the Rust sources and no built C library, because the pyo3 module keeps every exported C function (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`) and the ctypes layer loads them from the module file as its last place to look.
The wheels for free-threaded Python 3.14t are built with `--no-default-features --features free-threaded`, which turns off abi3 and declares that the module runs without the GIL.
The release workflow uploads both as artifacts named `extra-...`, and the job `publish` does not take them.
