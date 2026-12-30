using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Diamond;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_diamond_capi";
    internal const string Variable = "RICEMATH_DIAMOND_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_diamond_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_diamond_capi.dylib" : "libricemath_diamond_capi.so";
    }

    internal static string Text(nint p) => Marshal.PtrToStringUTF8(p) ?? string.Empty;

    internal static string Fixed(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }

    internal static nuint Size(string name, int value)
    {
        if (value < 0)
        {
            throw new ArgumentOutOfRangeException(name, value, "The size must not be negative.");
        }

        return (nuint)value;
    }

    internal static nuint Pairs(string name, int length)
    {
        if ((length & 1) != 0)
        {
            throw new ArgumentException("The length must be even: complex numbers are pairs re, im.", name);
        }

        return (nuint)(length / 2);
    }

    internal static long Mul(long a, long b) => Math.Min(a * b, 1L << 22);

    internal static long Pow(long b, int n)
    {
        long r = 1;
        for (int i = 0; i < n && r < (1L << 22); i++)
        {
            r *= b;
        }

        return Math.Min(r, 1L << 22);
    }

    internal static int Len(long n) => (int)Math.Min(n, 1L << 22);

    internal static T[] Trim<T>(T[] buffer, int length) => buffer.Length == length ? buffer : buffer[..length];

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Library)
        {
            return 0;
        }

        string file = FileName();
        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(Path.GetFullPath(env), out nint h))
            {
                return h;
            }

            throw new DllNotFoundException(
                $"The file named by {Variable} ({env}) cannot be loaded. Set {Variable} to the full path of {file}.");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        foreach (string dir in new[] { Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native"), AppContext.BaseDirectory })
        {
            string candidate = Path.Combine(dir, file);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint h))
            {
                return h;
            }
        }

        if (NativeLibrary.TryLoad(Library, assembly, path, out nint found))
        {
            return found;
        }

        throw new DllNotFoundException(
            $"The C library {file} was not found. Set the environment variable {Variable} to its full path, or put {file} on the system library path.");
    }
}
