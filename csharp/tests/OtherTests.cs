using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.Nufft.Tests;

internal static class OtherTests
{
    // The forms of this language come with its own task.
    private static readonly string[] Exceptions = ["rm_nufft_scratch_len_ratio", "rm_nufft_scratch_len_i64"];

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => Regex.IsMatch(p, @"^\dd$") ? p.ToUpperInvariant() : char.ToUpperInvariant(p[0]) + p[1..]));

    internal static string Coverage()
    {
        string header = File.ReadAllText(Environment.GetEnvironmentVariable("RICEMATH_NUFFT_HEADER") ?? "capi/include/ricemath_nufft.h");
        string[] names = Regex.Matches(header, @"int32_t (rm_nufft_\w+)\(").Select(m => m.Groups[1].Value).ToArray();
        HashSet<string> methods = typeof(Transform).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        Check.That(names.Length > 40, "header has too few functions: " + names.Length);
        foreach (string n in names)
        {
            string core = n["rm_nufft_".Length..];
            if (core.EndsWith("_f32", StringComparison.Ordinal))
            {
                core = core[..^4];
            }

            Check.That(methods.Contains(Pascal(core)) || Exceptions.Contains(n), $"{n} has neither a method ({Pascal(core)}) nor an entry in the exception list");
        }

        return $"coverage ok: {names.Length} functions";
    }

    private static NufftException Expect(Action a)
    {
        try
        {
            a();
        }
        catch (NufftException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    internal static string Errors()
    {
        double[] p = [0.5];
        double[] c = [1.0, 0.0];
        NufftException e = Expect(() => Transform.Nufft1(p, c, 4, Sign.Minus, 1e-30));
        Check.That(e.Kind == ErrorKind.InvalidInput && e.Argument == "eps", "eps: " + e);
        e = Expect(() => Transform.Nudft1Direct([0.5, 0.6], c, 4, Sign.Plus));
        Check.That(e.Kind == ErrorKind.Length && e.Argument == "strengths", "length: " + e);
        Check.That(e.Expected != e.Found, "expected and found differ");
        e = Expect(() => Transform.Nufft1([double.NaN], c, 4, Sign.Plus, 1e-9));
        Check.That(e.Kind == ErrorKind.InvalidInput && e.Argument == "points", "nan: " + e);
        e = Expect(() => Transform.Nufft1(p, [1.0], 4, Sign.Plus, 1e-9));
        Check.That(e.Kind == ErrorKind.Length, "odd complex array: " + e);
        e = Expect(() => Transform.Nufft12D(p, c, [0, 4], Sign.Plus, 1e-9));
        Check.That(e.Kind is ErrorKind.InvalidInput or ErrorKind.Length, "zero axis: " + e);
        e = Expect(() => Transform.Nufft1Batch(p, c, 4, 0, Sign.Plus, 1e-9, ModeOrder.Fft));
        Check.That(e.Argument == "count", "count: " + e);
        Check.That(Transform.Nufft1(p, c, 4, Sign.Plus, 1e-9).Length == 8, "call after errors");
        return $"errors ok: {e.Kind} {e.Argument}";
    }

    internal static string Threads()
    {
        Row r = Fixtures.Rows("type1_1d")[0];
        double[] p = Fixtures.Nums(r.Args[2]);
        double[] c = Fixtures.Nums(r.Args[3]);
        long n = long.Parse(r.Args[1], System.Globalization.CultureInfo.InvariantCulture);
        Sign s = Fixtures.Sign(r.Args[0]);
        double[] want = Transform.Nufft1(p, c, n, s, 1e-12);
        Exception?[] failures = new Exception?[4];
        Thread[] ts = Enumerable.Range(0, 4).Select(i => new Thread(() =>
        {
            try
            {
                for (int k = 0; k < 50; k++)
                {
                    Fixtures.Close(Transform.Nufft1(p, c, n, s, 1e-12), want, 0, "thread " + i);
                }
            }
            catch (InvalidOperationException ex)
            {
                failures[i] = ex;
            }
        })).ToArray();
        foreach (Thread t in ts)
        {
            t.Start();
        }

        foreach (Thread t in ts)
        {
            t.Join();
        }

        Check.That(failures.All(f => f is null), "thread failure: " + failures.FirstOrDefault(f => f is not null));
        return "threads ok: 4 threads";
    }

    internal static string Loader()
    {
        bool ok = NativeLoader.TryLoad("/nonexistent/none.so", null, false, out IntPtr h, out string message);
        Check.That(!ok && h == IntPtr.Zero, "a missing file must not load");
        Check.That(message.Contains(NativeLoader.VariableName, StringComparison.Ordinal) && message.Contains(NativeLoader.FileName, StringComparison.Ordinal), "message: " + message);
        return "loader ok: " + NativeLoader.RuntimeFolder;
    }

    internal static string Example()
    {
        double[] modes = Transform.Nufft1([0.0, Math.PI / 2], [1.0, 0.0, 0.0, 1.0], 3, Sign.Plus, 1e-9);
        string output = string.Concat(Enumerable.Range(0, 3).Select(k =>
            FormattableString.Invariant($"mode {k - 1}: {Math.Round(modes[2 * k], 6) + 0.0:F6} {Math.Round(modes[2 * k + 1], 6) + 0.0:F6}\n")));
        string readme = File.ReadAllText(Environment.GetEnvironmentVariable("RICEMATH_NUFFT_README") ?? "csharp/README.md");
        Match m = Regex.Match(readme, "Output:\\n\\n```\\n(.*?)```", RegexOptions.Singleline);
        Check.That(m.Success && m.Groups[1].Value.Replace("\r", string.Empty, StringComparison.Ordinal) == output, "README output differs from the example: " + output);
        Check.That(readme.Contains("<!-- user-page -->", StringComparison.Ordinal), "README lacks the user-page mark");
        return "example ok";
    }
}
