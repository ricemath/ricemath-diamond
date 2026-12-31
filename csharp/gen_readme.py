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
    for raw in re.split(r"(?m)^(?=### )", text)[1:]:
        block = re.split(r"(?m)^## ", raw)[0].rstrip()
        m = re.match(r"### `?([A-Za-z0-9_]+)`?\n", block)
        if m is None:
            message = "a function section has no heading"
            raise SystemExit(message)
        name = pascal(m.group(1))
        rest = block[m.end():].replace(
            "../methods/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/methods/",
        ).replace(
            "../images/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/images/",
        )
        call = f"**C# call:** `Diamond.{name}(...)`, with `double` or with `float` arguments."
        out.append(f"### {name}\n\n{call}\n{rest}\n")
    return "\n".join(out)


HEAD = (
    "# diamond, for C# and .NET\n"
    "\n"
    "<!-- user-page -->\n"
    "\n"
    + check_pages.LANGUAGES
    + (
        "\n"
        "\n"
        "The assembly `RiceMath.Diamond` gives a C#, F# or Visual Basic program the "
        "diamond-norm distance between two quantum channels, and bounds on it. It works "
        "with systems of 16 levels or fewer.\n"
        "\n"
        "Some machines change a small quantum system in a known way. Examples are a "
        "quantum computer gate and a noisy wire. Two such machines can look alike and "
        "still act a little differently. This library gives a number for how different "
        "they are. A small number means that nothing can tell them apart easily.\n"
        "\n"
        "The assembly calls the C library with source-generated `LibraryImport` calls. "
        "It needs no other package.\n"
        "\n"
        "## Install\n"
        "\n"
        ".NET 10 or later is needed. Add the package to your project:\n"
        "\n"
        "```sh\n"
        "dotnet add package RiceMath.Diamond --version 0.2.0\n"
        "```\n"
        "\n"
        "If the registry does not have this version, build it from the source:\n"
        "\n"
        "You need a Rust toolchain and the .NET SDK.\n"
        "\n"
        "```sh\n"
        "git clone https://github.com/ricemath/ricemath-diamond\n"
        "cd ricemath-diamond\n"
        "cargo build --release --manifest-path capi/Cargo.toml\n"
        "dotnet build csharp/src/RiceMath.Diamond.csproj\n"
        "```\n"
        "\n"
        "The package holds the C library for each platform, in the folder "
        "`runtimes/<platform>/native/`. You do not install a C library.\n"
        "\n"
        "Platforms in the package: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` "
        "and `win-x64`. The package has no C library for `win-arm64`: no workflow builds "
        "that platform. On `win-arm64`, build the C library and set "
        "`RICEMATH_DIAMOND_LIB`.\n"
        "\n"
        "The assembly finds the C library file `libricemath_diamond_capi.so` (`.dylib` "
        "on macOS, `ricemath_diamond_capi.dll` on Windows) in this order:\n"
        "\n"
        "1. the file named by the environment variable `RICEMATH_DIAMOND_LIB`,\n"
        "2. a library packed with the assembly,\n"
        "3. the system library path.\n"
        "\n"
        "When none works, the error message names the variable and the file name.\n"
        "\n"
        "## Quick start\n"
        "\n"
        "This program finds the trace norm of a matrix with the numbers 3 and -4 on its "
        "diagonal. A complex matrix is one array of pairs re, im, row by row.\n"
        "\n"
        "```csharp\n"
        "using System;\n"
        "using RiceMath.Diamond;\n"
        "\n"
        "double[] a = { 3, 0, 0, 0, 0, 0, -4, 0 };\n"
        'Console.WriteLine(Diamond.TraceNorm(2, a).ToString("F6"));\n'
        "try\n"
        "{\n"
        "    Diamond.TraceNorm(17, new double[2]);\n"
        "}\n"
        "catch (DiamondException e)\n"
        "{\n"
        '    Console.WriteLine(e.Kind + " " + e.Field);\n'
        "}\n"
        "```\n"
        "\n"
        "```text\n"
        "7.000000\n"
        "InvalidInput d\n"
        "```\n"
        "\n"
        "Run it with `RICEMATH_DIAMOND_LIB=target/release/libricemath_diamond_capi.so "
        "dotnet run`.\n"
        "\n"
        "## F# and Visual Basic\n"
        "\n"
        "The same assembly works in F#:\n"
        "\n"
        "```fsharp\n"
        "open RiceMath.Diamond\n"
        "\n"
        "let a = [| 3.0; 0.0; 0.0; 0.0; 0.0; 0.0; -4.0; 0.0 |]\n"
        'printfn "%.6f" (Diamond.TraceNorm(2, System.ReadOnlySpan<double>(a)))\n'
        "```\n"
        "\n"
        "```text\n"
        "7.000000\n"
        "```\n"
        "\n"
        "And in Visual Basic:\n"
        "\n"
        "```vb\n"
        "Imports RiceMath.Diamond\n"
        "\n"
        "Module Example\n"
        "    Sub Main()\n"
        "        Dim a() As Double = {3, 0, 0, 0, 0, 0, -4, 0}\n"
        '        Console.WriteLine(Diamond.TraceNorm(2, a).ToString("F6"))\n'
        "    End Sub\n"
        "End Module\n"
        "```\n"
        "\n"
        "```text\n"
        "7.000000\n"
        "```\n"
        "\n"
        "## How to read an error\n"
        "\n"
        "A call that the C library rejects throws `DiamondException`. `Kind` is an "
        "`ErrorKind`: `InvalidInput` (a bad argument), `NoValue` (the input is valid but "
        "the calculation gives no value), `NullPointer`, `Panic` or `UnknownError`. "
        "`Field` names the argument and `Reason` says why. The other properties give the "
        "numbers of the error detail when the library sets them: `Expected`, `Found`, "
        "`Index`, `ExpectedValue`, `FoundValue` and `ParameterPosition`. The program "
        "goes on after the error. A negative size throws `ArgumentOutOfRangeException`, "
        "and an odd length of a complex array throws `ArgumentException`.\n"
        "\n"
        "## Number types\n"
        "\n"
        "Each function has a form for `double` and a form for `float`. A function with a "
        "pair of bounds returns `Bounds` or `BoundsF32`. `HermitianEigen` returns "
        "`Eigen` or `EigenF32`. A count of copies is a `uint`. An array argument is a "
        "`ReadOnlySpan<double>` or `ReadOnlySpan<float>`; an array or a `Span` converts "
        "to it.\n"
        "\n"
        "Each call uses its own memory and keeps none after the call. The methods can be "
        "called from many threads at the same time. No function of the C library takes a "
        "callback, so no method takes a delegate.\n"
        "\n"
        "## Functions not called in this way\n"
        "\n"
        "Every function of the C library has a C# method, except these three. No status "
        "code reaches your program.\n"
        "\n"
        "- `rm_diamond_error_kind`: the kind is read into `ErrorKind`.\n"
        "- `rm_diamond_error_kind_name`: the name of the kind is in the message of the "
        "exception.\n"
        "- `rm_diamond_version`: it is the property `Diamond.Version`.\n"
        "\n"
        "## Functions\n"
        "\n"
    )
)

TAIL = (
    "\n"
    "## Release notes\n"
    "\n"
    "- 0.1.2: the first C# package. Every function of the C library, in `double` and "
    "`float` form.\n"
    "\n"
    "## Help\n"
    "\n"
    "The code is at https://github.com/ricemath/ricemath-diamond/tree/main/csharp . "
    "Report a problem there.\n"
    "\n"
)


def write_readme(target: Path) -> int:
    """Write the README of the C# package to target; return the count of characters."""
    parts = (HEAD, sections(), TAIL, check_pages.FOOTER, "\n")
    return target.write_text("".join(parts))


write_readme(ROOT / "csharp" / "README.md")
