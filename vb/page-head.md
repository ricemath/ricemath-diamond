# diamond, for Visual Basic

<!-- user-page -->

@LANGUAGES@

This page is for Visual Basic (VB.NET) on .NET 10 or later. A Visual Basic program calls the assembly `RiceMath.Diamond`. The assembly gives the diamond-norm distance between two quantum channels, and bounds on it. It works with systems of 16 levels or fewer.

VBA in Office (Excel macros) is not covered here. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md).

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily.

## Install

Add the package to your project:

```sh
dotnet add package RiceMath.Diamond --version 0.2.0
```

If the registry does not have this version, build it from the source:

You need a Rust toolchain and the .NET SDK.

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
export RICEMATH_DIAMOND_LIB=$PWD/target/release/libricemath_diamond_capi.so
```

Then add a project reference to `csharp/src/RiceMath.Diamond.csproj` in the project file of your program:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Diamond.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_DIAMOND_LIB` to the full path of the built C library file. On macOS the file ends in `.dylib`. On Windows the file is `ricemath_diamond_capi.dll`. When the variable is not set, the assembly looks in the system library path. When no library is found, the error message names the variable and the file name.

## Quick start

This program finds the trace norm of a matrix with the numbers 3 and -4 on its diagonal. A complex matrix is one array of pairs re, im, row by row. Then it gives a size that the library rejects, and prints the kind and the field of the error.

```vb
Imports System
Imports RiceMath.Diamond

Module Example
    Sub Main()
        Dim a() As Double = {3, 0, 0, 0, 0, 0, -4, 0}
        Console.WriteLine(Diamond.TraceNorm(2, a).ToString("F6"))
        Try
            Diamond.TraceNorm(17, New Double(1) {})
        Catch e As DiamondException
            Console.WriteLine(e.Kind.ToString() & " " & e.Field)
        End Try
    End Sub
End Module
```

```text
7.000000
InvalidInput d
```

Run it with `RICEMATH_DIAMOND_LIB=target/release/libricemath_diamond_capi.so dotnet run --project vb/example/Example.vbproj`.

## How to read an error

A call that the C library rejects throws `DiamondException`. `Kind` is an `ErrorKind`: `InvalidInput` (a bad argument), `NoValue` (the input is valid but the calculation gives no value), `NullPointer`, `Panic` or `UnknownError`. `Field` names the argument and `Reason` says why. Use `Catch e As DiamondException` to read them. A negative size throws `ArgumentOutOfRangeException`, and an odd length of a complex array throws `ArgumentException`.

## Results with a standard deviation

This library has no call that gives a measured number with a standard deviation. Each result is one number, an array, or a pair of bounds.

## Number types

Each function has a form for `Double` and a form for `Single`. A function with a pair of bounds returns `Bounds` or `BoundsF32`: read `Lower` and `Upper`. `HermitianEigen` returns `Eigen` or `EigenF32`: read `Values` and `Vectors`. A count of copies is a `UInteger`. An array argument is an array such as `Double()`.

## Functions

The table has one line for each function. The sections after it tell more.
