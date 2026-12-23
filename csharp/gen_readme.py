"""Write csharp/README.md: fixed text plus the function sections of docs/pages/functions.md.

Use: python3 -I csharp/gen_readme.py (from the repository root). Standard library only.
"""
import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
check_pages = importlib.import_module("check_pages")


def pascal(name: str) -> str:
    """Return PascalCase of a snake_case name."""
    return "".join(p.capitalize() for p in name.split("_"))


def sections() -> str:
    """Return the function sections of functions.md, renamed for C#."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    out = []
    for block in re.split(r"(?m)^(?=### )", text)[1:]:
        block = re.split(r"(?m)^## ", block)[0].rstrip()
        m = re.match(r"### `?([A-Za-z0-9_]+)`?\n", block)
        if m is None:
            raise SystemExit("a function section has no heading")
        name = pascal(m.group(1))
        rest = block[m.end():]
        out.append(f"### {name}\n\n**C# call:** `Diamond.{name}(...)`, with `double` or with `float` arguments.\n{rest}\n")
    return "\n".join(out)


HEAD = """# diamond, for C# and .NET

<!-- user-page -->

""" + check_pages.LANGUAGES + """

The assembly `RiceMath.Diamond` gives a C#, F# or Visual Basic program the diamond-norm distance between two quantum channels, and bounds on it. It works with systems of 16 levels or fewer.

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily.

The assembly calls the C library with source-generated `LibraryImport` calls. It needs no other package.

## Install

.NET 10 or later is needed. Add the package to your project:

```sh
dotnet add package RiceMath.Diamond --version 0.1.2
```

The package holds the C library for each platform, in the folder `runtimes/<platform>/native/`. You do not install a C library.

Platforms in the package: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`. The package has no C library for `win-arm64`: no workflow builds that platform. On `win-arm64`, build the C library and set `RICEMATH_DIAMOND_LIB`.

Build the C library and the assembly from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release --manifest-path capi/Cargo.toml
dotnet build csharp/src/RiceMath.Diamond.csproj
```

The assembly finds the C library file `libricemath_diamond_capi.so` (`.dylib` on macOS, `ricemath_diamond_capi.dll` on Windows) in this order:

1. the file named by the environment variable `RICEMATH_DIAMOND_LIB`,
2. a library packed with the assembly,
3. the system library path.

When none works, the error message names the variable and the file name.

## Quick start

This program finds the trace norm of a matrix with the numbers 3 and -4 on its diagonal. A complex matrix is one array of pairs re, im, row by row.

```csharp
using System;
using RiceMath.Diamond;

double[] a = { 3, 0, 0, 0, 0, 0, -4, 0 };
Console.WriteLine(Diamond.TraceNorm(2, a).ToString("F6"));
try
{
    Diamond.TraceNorm(17, new double[2]);
}
catch (DiamondException e)
{
    Console.WriteLine(e.Kind + " " + e.Field);
}
```

```text
7.000000
InvalidInput d
```

Run it with `RICEMATH_DIAMOND_LIB=target/release/libricemath_diamond_capi.so dotnet run`.

## F# and Visual Basic

The same assembly works in F#:

```fsharp
open RiceMath.Diamond

let a = [| 3.0; 0.0; 0.0; 0.0; 0.0; 0.0; -4.0; 0.0 |]
printfn "%.6f" (Diamond.TraceNorm(2, System.ReadOnlySpan<double>(a)))
```

```text
7.000000
```

And in Visual Basic:

```vb
Imports RiceMath.Diamond

Module Example
    Sub Main()
        Dim a() As Double = {3, 0, 0, 0, 0, 0, -4, 0}
        Console.WriteLine(Diamond.TraceNorm(2, a).ToString("F6"))
    End Sub
End Module
```

```text
7.000000
```

## How to read an error

A call that the C library rejects throws `DiamondException`. `Kind` is an `ErrorKind`: `InvalidInput` (a bad argument), `NoValue` (the input is valid but the calculation gives no value), `NullPointer`, `Panic` or `UnknownError`. `Field` names the argument and `Reason` says why. The other properties give the numbers of the error detail when the library sets them: `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue` and `ParameterPosition`. The program goes on after the error. A negative size throws `ArgumentOutOfRangeException`, and an odd length of a complex array throws `ArgumentException`.

## Number types

Each function has a form for `double` and a form for `float`. A function with a pair of bounds returns `Bounds` or `BoundsF32`. `HermitianEigen` returns `Eigen` or `EigenF32`. A count of copies is a `uint`. An array argument is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; an array or a `Span` converts to it.

Each call uses its own memory and keeps none after the call. The methods can be called from many threads at the same time. No function of the C library takes a callback, so no method takes a delegate.

## Functions not called in this way

Every function of the C library has a C# method, except these three. No status code reaches your program.

- `rm_diamond_error_kind`: the kind is read into `ErrorKind`.
- `rm_diamond_error_kind_name`: the name of the kind is in the message of the exception.
- `rm_diamond_version`: it is the property `Diamond.Version`.

## Functions

"""

TAIL = """
## Release notes

- 0.1.2: the first C# package. Every function of the C library, in `double` and `float` form.

## Help

The code is at https://github.com/ricemath/ricemath-diamond/tree/main/csharp . Report a problem there.

"""


def main() -> None:
    body = HEAD + sections() + TAIL + check_pages.FOOTER + "\n"
    (ROOT / "csharp/README.md").write_text(body)


main()
