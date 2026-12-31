"""Write the Kotlin wrapper Diamond.kt and kotlin/README.md.

Use: python3 -I kotlin/gen_kotlin.py (from the repository root). Standard library only.
The wrapper only forwards to the Java methods; it holds no calculation and no native call.
"""
import importlib.util
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SPEC = importlib.util.spec_from_file_location("gen_methods", ROOT / "java/gen_methods.py")
assert _SPEC and _SPEC.loader
_MOD = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_MOD)
camel = _MOD.camel  # reuse the Java generator's function

JAVA = ROOT / "java/src/main/java/com/ricemath/diamond/Diamond.java"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/diamond/kotlin/Diamond.kt"
PAGE = ROOT / "kotlin/README.md"

KT_TYPES = {"double": "Double", "float": "Float", "int": "Int", "long": "Long",
            "double[]": "DoubleArray", "float[]": "FloatArray"}
RET_TYPES = KT_TYPES | {"Bounds": "Bounds<Double>", "BoundsF32": "Bounds<Float>"} | {
    "Eigen": "Eigen<DoubleArray>", "EigenF32": "Eigen<FloatArray>", "String": "String"}

HEAD = '''package com.ricemath.diamond.kotlin

import com.ricemath.diamond.Diamond as JavaDiamond

/** The exception that a call throws when the C library rejects the input. It has `kind`, `field` and `reason`. */
typealias DiamondException = com.ricemath.diamond.DiamondException

/** The kind of an error: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. */
typealias ErrorKind = com.ricemath.diamond.ErrorKind

/**
 * A lower and an upper bound of a number.
 *
 * @property lower the number cannot be below this value
 * @property upper the number cannot be above this value
 */
data class Bounds<T>(val lower: T, val upper: T)

/**
 * The eigenvalues and eigenvectors of a Hermitian matrix.
 *
 * @property values the eigenvalues, from the smallest to the largest
 * @property vectors the eigenvectors as a row-major complex matrix, pairs re, im
 */
data class Eigen<T>(val values: T, val vectors: T)

/** Diamond-norm calls of the C library. Each call forwards to the Java class of the same name. */
object Diamond {
    /**
     * Gives the version of the C library.
     *
     * @return the version text
     */
    fun version(): String = JavaDiamond.version()
'''


def camel_doc(java_text: str) -> list:
    """Return name -> list of (doc lines, return type, params) for each Java method."""
    out = []
    pat = re.compile(r"/\*\*(.*?)\*/\s*public static (\S+) (\w+)\((.*?)\) \{", re.DOTALL)
    for m in pat.finditer(java_text):
        doc, ret, name, params = m.groups()
        plist = [p.rsplit(" ", 1) for p in params.split(", ")] if params.strip() else []
        pdoc = dict(re.findall(r"@param (\w+) (.*)", doc))
        c_name = re.search(r"C function (rm_diamond_\w+)", doc)
        out.append((name, ret, plist, pdoc, c_name.group(1) if c_name else ""))
    return out


def kotlin_source() -> str:
    """Return the text of Diamond.kt."""
    parts = [HEAD]
    for name, ret, plist, pdoc, cname in camel_doc(JAVA.read_text()):
        if name == "version":
            continue
        f32 = "float" in [t.replace("[]", "") for t, _ in plist]
        sig = []
        for t, n in plist:
            default = " = " + ("0.5f" if f32 else "0.5") if n == "prior" else ""
            sig.append(f"{n}: {KT_TYPES[t]}{default}")
        args = ", ".join(n for _, n in plist)
        call = f"JavaDiamond.{name}({args})"
        if ret in ("Bounds", "BoundsF32"):
            call = f"JavaDiamond.{name}({args}).let {{ Bounds(it.lower(), it.upper()) }}"
        elif ret in ("Eigen", "EigenF32"):
            call = f"JavaDiamond.{name}({args}).let {{ Eigen(it.values(), it.vectors()) }}"
        doc = ["    /**", f"     * Calls the C function {cname}."]
        if any(n == "prior" for _, n in plist):
            doc.append("     * The default prior is one half.")
        doc.append("     *")
        for _, n in plist:
            doc.append(f"     * @param {n} {pdoc.get(n, n)}")
        doc.extend(("     * @return the result", "     * @throws DiamondException when the C library rejects the input", "     */"))
        parts.append("\n" + "\n".join(doc) + f"\n    fun {name}({', '.join(sig)}): {RET_TYPES[ret]} =\n        {call}\n")
    parts.append("}\n")
    return "".join(parts)


NU = "in the unit of `a`"
TABLE = {
    "hermitianEigenvalues": ("`d` (count, 1 to 16), `a` (Hermitian matrix, complex pairs)", f"`d` real numbers, {NU}"),
    "hermitianEigen": ("`d`, `a` as above", f"`Eigen`: `values` {NU}, `vectors` (complex matrix, no unit)"),
    "psdSqrt": ("`d`, `a` (positive semidefinite matrix)", "complex matrix, in the square root of the unit of `a`"),
    "traceNorm": ("`d`, `a` (Hermitian matrix)", f"one number, 0 or more, {NU}"),
    "operatorNorm": ("`d`, `a` (Hermitian matrix)", f"one number, 0 or more, {NU}"),
    "helstromSuccess": ("`d`, `prior` (0 to 1, no unit, default 0.5), `rho`, `sigma` (states, no unit)", "probability, 0 to 1, no unit"),
    "choiFromKraus": ("`dIn`, `dOut` (counts), `kraus` (complex matrices, no unit)", "Choi matrix, complex, no unit"),
    "choiOfUnitary": ("`d`, `u` (unitary matrix, no unit)", "Choi matrix, complex, no unit"),
    "choiOutputTrace": ("`dIn`, `dOut`, `j` (Choi matrix, no unit)", "complex matrix, no unit"),
    "diamondBounds": ("`dIn`, `dOut`, `j` (Choi matrix, no unit)", "`Bounds`: `lower` and `upper`, no unit"),
    "diamondDistanceBounds": ("`dIn`, `dOut`, `j1`, `j2` (Choi matrices, no unit)", "`Bounds`: `lower` and `upper`, no unit"),
    "diamondLowerAt": ("`dIn`, `dOut`, `j`, `sigma` (Choi matrix and state, no unit)", "one number, no unit"),
    "diamondLowerProduct": ("`dIn`, `dOut`, `j`, `ket` (Choi matrix and vector, no unit)", "one number, no unit"),
    "unitaryDiamondFromPhases": ("`phases` (radians)", "one number, 0 to 2, no unit"),
    "unitaryDiamondQubit": ("`u`, `v` (qubit unitaries, no unit)", "one number, 0 to 2, no unit"),
    "unitaryDiscriminationFromPhases": ("`prior` (0 to 1, default 0.5), `phases` (radians)", "probability, 0 to 1, no unit"),
    "unitaryDiscriminationQubit": ("`prior` (0 to 1, default 0.5), `u`, `v` (qubit unitaries)", "probability, 0 to 1, no unit"),
    "pauliTwirl": ("`n` (qubits), `j` (Choi matrix, no unit)", "Choi matrix, complex, no unit"),
    "averageGateFidelity": ("`d`, `j` (Choi matrix, no unit)", "one number, 0 to 1, no unit"),
    "pauliDiagonalDiamond": ("`n` (qubits), `c` (real numbers, no unit)", "one number, no unit"),
    "pauliChannelDiamond": ("`n` (qubits), `p`, `q` (probabilities, no unit)", "one number, no unit"),
    "qubitPtmDiamond": ("`a`, `b` (real numbers, no unit)", "one number, no unit"),
    "depolarizingDiamond": ("`d`, `p`, `q` (probabilities, no unit)", "one number, no unit"),
    "schattenNorm": ("`d`, `a` (matrix), `p` (order, 1 or more)", f"one number, 0 or more, {NU}"),
    "stateFidelity": ("`d`, `rho`, `sigma` (states, no unit)", "one number, 0 to 1, no unit"),
    "weylChannelDiamond": ("`d`, `p`, `q` (probabilities, no unit)", "one number, no unit"),
    "dephasingDiamond": ("`d`, `p`, `q` (probabilities, no unit)", "one number, no unit"),
    "weylChannelChoi": ("`d`, `p` (probabilities, no unit)", "Choi matrix, complex, no unit"),
    "pauliTransferMatrix": ("`n` (qubits), `j` (Choi matrix, no unit)", "real matrix, no unit"),
    "processFidelity": ("`d`, `j` (Choi matrix, no unit)", "one number, 0 to 1, no unit"),
    "unitarity": ("`n` (qubits), `j` (Choi matrix, no unit)", "one number, no unit"),
    "unitaryDiamondCopiesFromPhases": ("`phases` (radians), `copies` (`Long`, 0 to 4294967295)", "one number, no unit"),
    "unitaryDiscriminationCopiesFromPhases": ("`prior` (default 0.5), `phases` (radians), `copies` (`Long`)", "probability, 0 to 1, no unit"),
    "copiesForPerfectDiscrimination": ("`phases` (radians)", "a count of copies (`Long`)"),
    "pauliChannelDiscrimination": ("`prior` (default 0.5), `n` (qubits), `p`, `q` (probabilities)", "probability, 0 to 1, no unit"),
    "depolarizingDiscrimination": ("`prior` (default 0.5), `d`, `p`, `q` (probabilities)", "probability, 0 to 1, no unit"),
    "qubitPtmDiscrimination": ("`prior` (default 0.5), `a`, `b` (real numbers, no unit)", "probability, 0 to 1, no unit"),
}


def sections() -> str:
    """Return the function sections of functions.md, renamed for Kotlin."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    out = []
    for block in re.split(r"(?m)^(?=### )", text)[1:]:
        block = re.split(r"(?m)^## ", block)[0].split("\n---\n")[0].rstrip()
        m = re.match(r"### `?([A-Za-z0-9_]+)`?\n", block)
        if m is None:
            continue
        name = camel(m.group(1))
        call = f"**Kotlin call:** `Diamond.{name}(...)`, with `DoubleArray` or with `FloatArray` arguments."
        rest = block[m.end():].replace(
            "../methods/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/methods/",
        ).replace(
            "../images/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/images/",
        )
        out.append(f"### {name}\n\n{call}\n{rest}\n")
    return "\n".join(out)


def page() -> str:
    """Return the text of kotlin/README.md."""
    old = PAGE.read_text()
    marker = "<!-- package: in preparation -->"
    if marker not in old:
        marker = "The package `com.ricemath.diamond.kotlin` gives"
    head = old.split(marker)[0]
    foot = old[old.rindex("---\n**[justanyone.com]"):]
    names = [n for n, *_ in camel_doc(JAVA.read_text()) if n != "version"]
    uniq = list(dict.fromkeys(names))
    rows = "\n".join(f"| `{n}` | {TABLE[n][0]} | {TABLE[n][1]} |" for n in uniq)
    body = f'''The package `com.ricemath.diamond.kotlin` gives a Kotlin program the diamond-norm distance between two quantum channels, and bounds on it. It works with systems of 16 levels or fewer.

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily.

The package is a thin layer over the Java package. It has named arguments, default arguments and results with field names. It does no calculation. It is for the desktop and server JVM, Java 22 or later. It is not for Android.

## Install

Add the Java package to your project with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-diamond</artifactId>
  <version>0.2.0</version>
</dependency>
```

If the registry does not have this version, build the Java and Kotlin sources from the source folder:

You need a Rust toolchain, a JDK 22 or later, and `kotlinc`.

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
mkdir -p out
javac --release 22 -d out java/src/main/java/com/ricemath/diamond/*.java
kotlinc -jvm-target 22 -d out -cp out kotlin/src/main/kotlin/com/ricemath/diamond/kotlin/*.kt
```

Run a program with `java --enable-native-access=ALL-UNNAMED -Dricemath.diamond.lib=$PWD/target/release/libricemath_diamond_capi.so`. Put `out` and the file `kotlin-stdlib.jar` of your Kotlin install on the class path. Set `ricemath.diamond.lib` to the full path of the C library file. On macOS the file ends in `.dylib`. On Windows the file is `ricemath_diamond_capi.dll`.

## Quick start

This program finds the trace norm of a matrix with the numbers 3 and -4 on its diagonal. A complex matrix is one array of pairs re, im, row by row.

```kotlin
import com.ricemath.diamond.kotlin.Diamond
import com.ricemath.diamond.kotlin.DiamondException

fun main() {{
    val a = doubleArrayOf(3.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0, 0.0)
    println("%.6f".format(java.util.Locale.ROOT, Diamond.traceNorm(d = 2, a = a)))
    try {{
        Diamond.traceNorm(d = 17, a = DoubleArray(2))
    }} catch (e: DiamondException) {{
        println("${{e.kind}} ${{e.field}}")
    }}
}}
```

```text
7.000000
INVALID_INPUT d
```

## How to read an error

A call that the C library rejects throws `DiamondException`. It is an unchecked exception. `kind` is an `ErrorKind`: `INVALID_INPUT` (a bad argument), `NO_VALUE` (the input is valid but the calculation gives no value), `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field` names the argument and `reason` says why. The process goes on after an error.

## How to read a result with a standard deviation

No call of this library gives a standard deviation or a note. Each call gives the number, or a pair of bounds, and nothing else.

## Number types

Each function has a form for `Double` and a form for `Float`. A function with a pair of bounds returns `Bounds` with the fields `lower` and `upper`. `hermitianEigen` returns `Eigen` with the fields `values` and `vectors`. A count of copies is a `Long` from 0 to 4294967295. The default of `prior` is 0.5.

The library has no `bulk` call and no `batch` call now.

## Functions not called in this way

Every function of the C library has a Kotlin call, except these two. The kind of an error is `ErrorKind` and no status code reaches your program.

- `rm_diamond_error_kind`: the kind is read into `ErrorKind`.
- `rm_diamond_error_kind_name`: the name of the kind is the name of the `ErrorKind` value.

`Diamond.version()` gives the version of the C library.

## Table of functions

The `Float` form and the `Double` form share a line. Each function has the same inputs and result in both forms.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
{rows}

## Functions

{sections()}
## Release notes

- 0.1.2: the first Kotlin package, a layer over the Java package. Every function of the C library, in `Double` and `Float` form.

## Help

The code is at https://github.com/ricemath/ricemath-diamond/tree/main/kotlin . Report a problem there.

'''
    return head + body + foot


if __name__ == "__main__":
    OUT.write_text(kotlin_source())
    PAGE.write_text(page())
