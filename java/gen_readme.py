"""Write java/README.md: fixed text plus the function sections of docs/pages/functions.md.

Use: python3 -I java/gen_readme.py (from the repository root). Standard library only.
"""
import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
check_pages = importlib.import_module("check_pages")


def camel(name: str) -> str:
    """Return lowerCamelCase of a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def sections() -> str:
    """Return the function sections of functions.md, renamed for Java."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    out = []
    for block in re.split(r"(?m)^(?=### )", text)[1:]:
        text_block = re.split(r"(?m)^## ", block)[0].rstrip()
        m = re.match(r"### `?([A-Za-z0-9_]+)`?\n", text_block)
        name = camel(m.group(1))
        rest = text_block[m.end():].replace(
            "../methods/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/methods/",
        ).replace(
            "../images/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/images/",
        )
        call = f"**Java call:** `Diamond.{name}(...)`, with `double` or with `float` arguments."
        out.append(f"### {name}\n\n{call}\n{rest}\n")
    return "\n".join(out)


HEAD = """# diamond, for Java

<!-- user-page -->

""" + check_pages.LANGUAGES + """

The package `com.ricemath.diamond` gives a Java program the diamond-norm distance between two \
quantum channels, and bounds on it. It works with systems of 16 levels or fewer.

Some machines change a small quantum system in a known way. Examples are a quantum computer gate \
and a noisy wire. Two such machines can look alike and still act a little differently. This \
library gives a number for how different they are. A small number means that nothing can tell \
them apart easily.

The package calls the C library with the Foreign Function and Memory API of Java. It has no JNI \
code and no other package.

## Install

Java 22 or later is needed. Run the program with `--enable-native-access=ALL-UNNAMED`.

The jar holds the C library for each platform. You do not install a C library.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-diamond</artifactId>
  <version>0.2.0</version>
</dependency>
```

Gradle (Groovy):

```groovy
implementation 'com.ricemath:ricemath-diamond:0.2.0'
```

Gradle (Kotlin):

```kotlin
implementation("com.ricemath:ricemath-diamond:0.2.0")
```

If the registry does not have this version, build it from the source:

You need a Rust toolchain and a JDK 22 or later.

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release --manifest-path capi/Cargo.toml
mkdir -p out && javac --release 22 -d out java/src/main/java/com/ricemath/diamond/*.java
```

Platforms in the jar (the folder `native/<os>-<arch>/` of the jar):

- Linux x86_64 and aarch64
- macOS x86_64 and aarch64
- Windows x86_64

The loader copies the file of your platform to a private temporary folder, loads it and removes \
it when the program ends. When the jar holds no file for your platform, the error names the \
platform and the property `ricemath.diamond.lib`.

The package finds the C library file `libricemath_diamond_capi.so` (`.dylib` on macOS, \
`ricemath_diamond_capi.dll` on Windows) in this order:

1. the file named by the system property `ricemath.diamond.lib`,
2. the file named by the environment variable `RICEMATH_DIAMOND_LIB`,
3. a library packed in the jar,
4. the system library path.

When none works, the error message names the property and the file name.

## Quick start

This program finds the trace norm of a matrix with the numbers 3 and -4 on its diagonal. A \
complex matrix is one array of pairs re, im, row by row.

```java
import com.ricemath.diamond.Diamond;
import com.ricemath.diamond.DiamondException;

public class Example {
    public static void main(String[] args) {
        double[] a = {3, 0, 0, 0, 0, 0, -4, 0};
        System.out.println(String.format("%.6f", Diamond.traceNorm(2, a)));
        try {
            Diamond.traceNorm(17, new double[2]);
        } catch (DiamondException e) {
            System.out.println(e.getKind() + " " + e.getField());
        }
    }
}
```

```text
7.000000
INVALID_INPUT d
```

Run it with `java --enable-native-access=ALL-UNNAMED \
-Dricemath.diamond.lib=target/release/libricemath_diamond_capi.so -cp out:. Example`.

## How to read an error

A call that the C library rejects throws `DiamondException`. It is an unchecked exception. \
`getKind()` gives an `ErrorKind`: `INVALID_INPUT` (a bad argument), `NO_VALUE` (the input is \
valid but the calculation gives no value), `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. \
`getField()` names the argument and `getReason()` says why. The other getters give the numbers \
of the error detail when the library sets them: `getExpected()`, `getFound()`, `getIndex()`, \
`getExpectedValue()`, `getFoundValue()` and `getParameter()`. The program goes on after the error.

## Number types

Each function has a form for `double` and a form for `float`. A function with a pair of bounds \
returns `Bounds` or `BoundsF32`. `hermitianEigen` returns `Eigen` or `EigenF32`. A count of \
copies is a `long` from 0 to 4294967295.

Each call uses its own memory and keeps none after the call. The methods can be called from many \
threads at the same time.

## Functions not called in this way

The plain and f32 functions have Java methods, except these two. The kind of an error is \
`ErrorKind` and no status code reaches your program.

- `rm_diamond_error_kind`: the kind is read into `ErrorKind`.
- `rm_diamond_error_kind_name`: the name of the kind is the name of the `ErrorKind` value.

`Diamond.version()` gives the version of the C library.

## Functions

"""

TAIL = """
## Release notes

- 0.1.2: the first Java package. Every function of the C library, in `double` and `float` form.

## Help

The code is at https://github.com/ricemath/ricemath-diamond/tree/main/java . Report a problem there.

"""


def main() -> None:
    """Write java/README.md."""
    header = (ROOT / "capi/include/ricemath_diamond.h").read_text()
    names = re.findall(r"int32_t (rm_diamond_\w+(?:_ratio|_i64))\(", header)
    deferred = ("\n## C number forms\n\n"
                "The forms of this language come with its own task. "
                "These C exports are excluded:\n\n"
                + ", ".join("`" + name + "`" for name in names) + ".\n")
    body = HEAD + sections() + deferred + TAIL + check_pages.FOOTER + "\n"
    (ROOT / "java/README.md").write_text(body)


main()
