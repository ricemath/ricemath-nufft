using System.Globalization;

namespace RiceMath.Nufft.Tests;

internal sealed record Row(string Function, string[] Args, double[] Value, double Scale);

internal static class Fixtures
{
    internal static string Path => Environment.GetEnvironmentVariable("RICEMATH_NUFFT_FIXTURES") ?? "tests/fixtures/values.tsv";

    internal static List<Row> Rows(string function)
    {
        List<Row> rows = [];
        foreach (string line in File.ReadAllLines(Path))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            if (f[0] == function)
            {
                rows.Add(new Row(f[0], f[1].Split(';'), Nums(f[3]), f[4].Length == 0 ? 1.0 : Num(f[4])));
            }
        }

        return rows.Count > 0 ? rows : throw new InvalidOperationException("no fixture rows for " + function);
    }

    internal static double Num(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    internal static double[] Nums(string text) =>
        text.Length == 0 ? [] : text.Split(',').Select(Num).ToArray();

    internal static float[] Floats(double[] v) => v.Select(x => (float)x).ToArray();

    internal static double[] Widen(float[] v) => v.Select(x => (double)x).ToArray();

    internal static long[] Shape(string text) => Nums(text).Select(x => (long)x).ToArray();

    internal static Sign Sign(string text) => text == "1" ? Nufft.Sign.Plus : Nufft.Sign.Minus;

    internal static void Close(double[] got, double[] expected, double tolerance, string what)
    {
        Check.That(got.Length == expected.Length, $"{what}: length {got.Length} instead of {expected.Length}");
        for (int i = 0; i < got.Length; i++)
        {
            Check.That(Math.Abs(got[i] - expected[i]) <= tolerance, $"{what}: item {i} is {got[i]}, expected {expected[i]} within {tolerance}");
        }
    }
}

internal static class Check
{
    internal static void That(bool ok, string what)
    {
        if (!ok)
        {
            throw new InvalidOperationException(what);
        }
    }
}
