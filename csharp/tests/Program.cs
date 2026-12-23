using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Diamond;

namespace RiceMath.Diamond.Tests;

/// <summary>Runs every test; the exit code is not zero when one fails.</summary>
public static class Program
{
    private static int failures;

    private static string root = ".";

    /// <summary>Counts a failure when the condition is false.</summary>
    internal static void Check(bool ok, string message)
    {
        if (!ok)
        {
            Interlocked.Increment(ref failures);
            Console.Error.WriteLine("FAIL: " + message);
        }
    }

    /// <summary>Runs the tests; the argument is the repository root.</summary>
    public static int Main(string[] args)
    {
        root = args.Length > 0 ? args[0] : ".";
        if (args.Length > 1)
        {
            Environment.SetEnvironmentVariable("RICEMATH_DIAMOND_LIB", args[1]);
        }

        Coverage();
        Errors();
        Callbacks();
        Replay("values.tsv", false);
        Replay("values_f32.tsv", true);
        Threads();
        Console.WriteLine(failures == 0 ? "csharp tests: ok" : $"csharp tests: {failures} failures");
        return failures == 0 ? 0 : 1;
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    /// <summary>Every function of the header has a method or a named reason in the README.</summary>
    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_diamond.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var methods = typeof(Diamond).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"^(?:int32_t|const char \*) ?rm_diamond_(\w+)\(", RegexOptions.Multiline))
        {
            string name = m.Groups[1].Value;
            count++;
            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string pascal = Pascal(f32 ? name[..^4] : name);
            bool has = methods.Contains(pascal);
            bool listed = readme.Contains("`rm_diamond_" + name + "`", StringComparison.Ordinal);
            Check(has || listed, "no method and no reason in csharp/README.md for rm_diamond_" + name);
            if (has && f32)
            {
                var overloads = typeof(Diamond).GetMethods().Where(x => x.Name == pascal).ToList();
                Check(overloads.Count >= 2, "no float overload for " + pascal);
            }
        }

        Check(count > 70, "header parse found only " + count + " functions");
    }

    /// <summary>The C library rejects bad input: an exception, not a stop.</summary>
    private static void Errors()
    {
        try
        {
            Diamond.TraceNorm(2, new double[3]);
            Check(false, "TraceNorm with a wrong length did not throw");
        }
        catch (DiamondException e)
        {
            Check(e.Kind == ErrorKind.InvalidInput, "kind of a wrong length: " + e.Kind);
            Check(e.Field.Length > 0 && e.Reason.Length > 0 && e.Message.Length > 0, "empty detail: " + e.Message);
            Check(e.ParameterPosition >= 0, "no parameter position");
        }

        try
        {
            Diamond.TraceNorm(-1, new double[2]);
            Check(false, "negative size did not throw");
        }
        catch (ArgumentOutOfRangeException)
        {
        }

        try
        {
            Diamond.TraceNorm(1, new double[1]);
            Check(false, "odd length did not throw");
        }
        catch (ArgumentException)
        {
        }

        try
        {
            Diamond.DepolarizingDiamond(2, double.NaN, 0.5);
            Check(false, "NaN probability did not throw");
        }
        catch (DiamondException e)
        {
            Check(e.Kind == ErrorKind.InvalidInput, "kind of NaN: " + e.Kind);
        }

        Check(Diamond.TraceNorm(1, new double[] { 3, 4 }) is > 4.99 and < 5.01, "trace norm of 3+4i");
        Check(Diamond.Version.Length > 0, "empty version");
    }

    /// <summary>The header has no function with a callback, so the library has no delegate parameter.</summary>
    private static void Callbacks()
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_diamond.h"));
        Check(!Regex.IsMatch(header, @"\(\*\w+\)\("), "the header has a callback; the binding needs a delegate");
    }

    private static double[] One(double v) => new[] { v };

    private static double[] Widen(float[] a) => a.Select(x => (double)x).ToArray();

    private static double[] Widen(Bounds b) => new[] { b.Lower, b.Upper };

    private static double[] Widen(BoundsF32 b) => new[] { (double)b.Lower, b.Upper };

    private static T[] Cut<T>(T[] a, int from, int to) => a[Math.Min(from, a.Length)..Math.Min(to, a.Length)];

    private static double[] Run64(string fn, int[] i, double[] a)
    {
        int h = a.Length / 2;
        int n = i.Length > 1 ? 2 * i[0] * i[1] * i[0] * i[1] : 0;
        int hn = i.Length > 0 ? 1 + (2 * i[0] * i[0]) : 0;
        return fn switch
        {
            "hermitian_eigenvalues" => Diamond.HermitianEigenvalues(i[0], a),
            "hermitian_eigen" => Diamond.HermitianEigen(i[0], a).Values,
            "psd_sqrt" => Diamond.PsdSqrt(i[0], a),
            "trace_norm" => One(Diamond.TraceNorm(i[0], a)),
            "operator_norm" => One(Diamond.OperatorNorm(i[0], a)),
            "helstrom_success" => One(Diamond.HelstromSuccess(i[0], a[0], Cut(a, 1, hn), Cut(a, hn, a.Length))),
            "choi_from_kraus" => Diamond.ChoiFromKraus(i[0], i[1], a),
            "choi_of_unitary" => Diamond.ChoiOfUnitary(i[0], a),
            "choi_output_trace" => Diamond.ChoiOutputTrace(i[0], i[1], a),
            "diamond_bounds" => Widen(Diamond.DiamondBounds(i[0], i[1], a)),
            "diamond_distance_bounds" => Widen(Diamond.DiamondDistanceBounds(i[0], i[1], Cut(a, 0, n), Cut(a, n, a.Length))),
            "diamond_lower_at" => One(Diamond.DiamondLowerAt(i[0], i[1], Cut(a, 0, n), Cut(a, n, a.Length))),
            "diamond_lower_product" => One(Diamond.DiamondLowerProduct(i[0], i[1], Cut(a, 0, n), Cut(a, n, a.Length))),
            "unitary_discrimination_from_phases" => One(Diamond.UnitaryDiscriminationFromPhases(a[0], Cut(a, 1, a.Length))),
            "unitary_discrimination_qubit" => One(Diamond.UnitaryDiscriminationQubit(a[0], Cut(a, 1, 9), Cut(a, 9, a.Length))),
            "unitary_diamond_from_phases" => One(Diamond.UnitaryDiamondFromPhases(a)),
            "unitary_diamond_qubit" => One(Diamond.UnitaryDiamondQubit(Cut(a, 0, 8), Cut(a, 8, a.Length))),
            "pauli_twirl" => Diamond.PauliTwirl(i[0], a),
            "average_gate_fidelity" => One(Diamond.AverageGateFidelity(i[0], a)),
            "pauli_diagonal_diamond" => One(Diamond.PauliDiagonalDiamond(i[0], a)),
            "pauli_channel_diamond" => One(Diamond.PauliChannelDiamond(i[0], Cut(a, 0, 1 << (2 * i[0])), Cut(a, 1 << (2 * i[0]), a.Length))),
            "qubit_ptm_diamond" => One(Diamond.QubitPtmDiamond(Cut(a, 0, h), Cut(a, h, a.Length))),
            "depolarizing_diamond" => One(Diamond.DepolarizingDiamond(i[0], a[0], a[1])),
            _ => throw new InvalidOperationException("no C# call for fixture function " + fn),
        };
    }

    private static double[] Run32(string fn, int[] i, float[] a)
    {
        int h = a.Length / 2;
        int n = i.Length > 1 ? 2 * i[0] * i[1] * i[0] * i[1] : 0;
        int hn = i.Length > 0 ? 1 + (2 * i[0] * i[0]) : 0;
        return fn switch
        {
            "hermitian_eigenvalues" => Widen(Diamond.HermitianEigenvalues(i[0], a)),
            "hermitian_eigen" => Widen(Diamond.HermitianEigen(i[0], a).Values),
            "psd_sqrt" => Widen(Diamond.PsdSqrt(i[0], a)),
            "trace_norm" => One(Diamond.TraceNorm(i[0], a)),
            "operator_norm" => One(Diamond.OperatorNorm(i[0], a)),
            "helstrom_success" => One(Diamond.HelstromSuccess(i[0], a[0], Cut(a, 1, hn), Cut(a, hn, a.Length))),
            "choi_from_kraus" => Widen(Diamond.ChoiFromKraus(i[0], i[1], a)),
            "choi_of_unitary" => Widen(Diamond.ChoiOfUnitary(i[0], a)),
            "choi_output_trace" => Widen(Diamond.ChoiOutputTrace(i[0], i[1], a)),
            "diamond_bounds" => Widen(Diamond.DiamondBounds(i[0], i[1], a)),
            "diamond_distance_bounds" => Widen(Diamond.DiamondDistanceBounds(i[0], i[1], Cut(a, 0, n), Cut(a, n, a.Length))),
            "diamond_lower_at" => One(Diamond.DiamondLowerAt(i[0], i[1], Cut(a, 0, n), Cut(a, n, a.Length))),
            "diamond_lower_product" => One(Diamond.DiamondLowerProduct(i[0], i[1], Cut(a, 0, n), Cut(a, n, a.Length))),
            "unitary_discrimination_from_phases" => One(Diamond.UnitaryDiscriminationFromPhases(a[0], Cut(a, 1, a.Length))),
            "unitary_discrimination_qubit" => One(Diamond.UnitaryDiscriminationQubit(a[0], Cut(a, 1, 9), Cut(a, 9, a.Length))),
            "unitary_diamond_from_phases" => One(Diamond.UnitaryDiamondFromPhases(a)),
            "unitary_diamond_qubit" => One(Diamond.UnitaryDiamondQubit(Cut(a, 0, 8), Cut(a, 8, a.Length))),
            "pauli_twirl" => Widen(Diamond.PauliTwirl(i[0], a)),
            "average_gate_fidelity" => One(Diamond.AverageGateFidelity(i[0], a)),
            "pauli_diagonal_diamond" => One(Diamond.PauliDiagonalDiamond(i[0], a)),
            "pauli_channel_diamond" => One(Diamond.PauliChannelDiamond(i[0], Cut(a, 0, 1 << (2 * i[0])), Cut(a, 1 << (2 * i[0]), a.Length))),
            "qubit_ptm_diamond" => One(Diamond.QubitPtmDiamond(Cut(a, 0, h), Cut(a, h, a.Length))),
            "depolarizing_diamond" => One(Diamond.DepolarizingDiamond(i[0], a[0], a[1])),
            _ => throw new InvalidOperationException("no C# call for fixture function " + fn),
        };
    }

    private static double Number(string text) => text.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" or "infinity" => double.PositiveInfinity,
        "-inf" or "-infinity" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static double[] Numbers(string field) =>
        field == "-" ? Array.Empty<double>() : field.Split(';').Select(Number).ToArray();

    private static double MaxDiff(double[] a, double[] b)
    {
        if (a.Length != b.Length)
        {
            return double.PositiveInfinity;
        }

        double m = 0;
        for (int k = 0; k < a.Length; k++)
        {
            m = Math.Max(m, Math.Abs(a[k] - b[k]));
        }

        return m;
    }

    /// <summary>Replays every row of one fixture file.</summary>
    private static void Replay(string file, bool f32)
    {
        var lines = File.ReadAllLines(Path.Combine(root, "tests/fixtures", file))
            .Where(l => l.Length > 0 && !l.StartsWith('#')).ToList();
        var header = lines[0].Split('\t').ToList();
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        int rows = 0;
        int errorRows = 0;
        foreach (string line in lines.Skip(1))
        {
            string[] r = line.Split('\t');
            string F(string c) => r[header.IndexOf(c)];
            string fn = F("function");
            string at = file + " " + fn + " " + F("case") + " " + F("args");
            string want = F("error");
            double[] args = Numbers(F("args"));
            int[] ints = Numbers(F("ints")).Select(d => (int)d).ToArray();
            rows++;
            try
            {
                double[] y = f32 ? Run32(fn, ints, args.Select(d => (float)d).ToArray()) : Run64(fn, ints, args);
                Check(want == "-", at + ": expected error " + want + ", got a value");
                if (want == "-")
                {
                    double bound = Number(F("k")) * eps * Number(F("scale"));
                    double[] o = Numbers(F("o"));
                    Check(MaxDiff(y, o) <= bound, at + ": route O error " + MaxDiff(y, o) + " bound " + bound);
                    if (F("x") != "-")
                    {
                        double[] xs = Numbers(F("x"));
                        Check(MaxDiff(y, xs) <= bound + MaxDiff(xs, o), at + ": route X error " + MaxDiff(y, xs));
                    }
                }
            }
            catch (DiamondException e)
            {
                errorRows++;
                bool fine = want == "NoValue" ? e.Kind == ErrorKind.NoValue
                    : want.StartsWith("InvalidInput:", StringComparison.Ordinal) && e.Kind == ErrorKind.InvalidInput
                        && want == "InvalidInput:" + e.Field;
                Check(fine, at + ": expected " + want + ", got " + e.Message);
            }
        }

        Check(rows > 300, file + ": too few rows: " + rows);
        Console.WriteLine($"{file}: {rows} rows, {errorRows} error rows");
    }

    /// <summary>Four threads call the library at the same time and get the serial result.</summary>
    private static void Threads()
    {
        double[] a = { 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0 };
        double serial = Diamond.TraceNorm(2, a);
        double[] results = new double[4];
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            double last = 0;
            for (int k = 0; k < 500; k++)
            {
                last = Diamond.TraceNorm(2, a);
            }

            results[t] = last;
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        foreach (double r in results)
        {
            Check(Math.Abs(r - serial) < 1e-12, "thread result " + r + " differs from " + serial);
        }
    }
}
