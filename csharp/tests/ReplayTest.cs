namespace RiceMath.Nufft.Tests;

internal static class ReplayTest
{
    internal static string Run()
    {
        int rows = 0;
        foreach (int prec in new[] { 64, 32 })
        {
            double eps = prec == 64 ? 1e-12 : 1e-5;
            foreach (Row r in Fixtures.Rows("type1_1d"))
            {
                double[] p = Fixtures.Nums(r.Args[2]);
                double[] c = Fixtures.Nums(r.Args[3]);
                long n = long.Parse(r.Args[1], System.Globalization.CultureInfo.InvariantCulture);
                Sign s = Fixtures.Sign(r.Args[0]);
                double[] got = prec == 64 ? Transform.Nufft1(p, c, n, s, eps)
                    : Fixtures.Widen(Transform.Nufft1(Fixtures.Floats(p), Fixtures.Floats(c), n, s, (float)eps));
                Fixtures.Close(got, r.Value, 10 * eps * r.Scale, "type1_1d f" + prec);
                rows++;
            }

            foreach (Row r in Fixtures.Rows("type2_1d"))
            {
                double[] p = Fixtures.Nums(r.Args[2]);
                double[] c = Fixtures.Nums(r.Args[3]);
                Sign s = Fixtures.Sign(r.Args[0]);
                double[] got = prec == 64 ? Transform.Nufft2(p, c, s, eps)
                    : Fixtures.Widen(Transform.Nufft2(Fixtures.Floats(p), Fixtures.Floats(c), s, (float)eps));
                Fixtures.Close(got, r.Value, 10 * eps * r.Scale, "type2_1d f" + prec);
                rows++;
            }

            for (int d = 2; d <= 3; d++)
            {
                foreach (Row r in Fixtures.Rows("type1_" + d + "d"))
                {
                    rows += Grid(d, 1, r, prec, eps);
                }

                foreach (Row r in Fixtures.Rows("type2_" + d + "d"))
                {
                    rows += Grid(d, 2, r, prec, eps);
                }
            }

            for (int d = 1; d <= 3; d++)
            {
                foreach (Row r in Fixtures.Rows("type3_" + d + "d"))
                {
                    rows += Type3(d, r, prec, eps);
                }
            }
        }

        foreach (Row r in Fixtures.Rows("type1_1d"))
        {
            double[] got = Transform.Nudft1Direct(Fixtures.Nums(r.Args[2]), Fixtures.Nums(r.Args[3]), long.Parse(r.Args[1], System.Globalization.CultureInfo.InvariantCulture), Fixtures.Sign(r.Args[0]));
            Fixtures.Close(got, r.Value, 10 * 1e-9 * r.Scale, "Nudft1Direct");
            rows++;
        }

        foreach (Row r in Fixtures.Rows("type2_1d"))
        {
            double[] got = Transform.Nudft2Direct(Fixtures.Nums(r.Args[2]), Fixtures.Nums(r.Args[3]), Fixtures.Sign(r.Args[0]));
            Fixtures.Close(got, r.Value, 10 * 1e-9 * r.Scale, "Nudft2Direct");
            rows++;
        }

        foreach (Row r in Fixtures.Rows("polar"))
        {
            double[] a = r.Args.Select(Fixtures.Num).ToArray();
            PolarValue pv = Transform.Polar(a[0], a[1], a[2], a[3], a[4]);
            double[] got = [pv.Amplitude, pv.AmplitudeStdDev, pv.Phase, pv.PhaseStdDev];
            for (int i = 0; i < 4; i++)
            {
                Check.That(Math.Abs(got[i] - r.Value[i]) <= 1e-14 * (1 + Math.Abs(r.Value[i])), $"polar item {i}: {got[i]} vs {r.Value[i]}");
            }

            rows++;
        }

        foreach (Row r in Fixtures.Rows("type1_1d_u"))
        {
            int n = int.Parse(r.Args[0], System.Globalization.CultureInfo.InvariantCulture);
            WithVariance res = Transform.Nufft1U(Fixtures.Nums(r.Args[1]), Fixtures.Nums(r.Args[2]), Fixtures.Nums(r.Args[3]), Fixtures.Nums(r.Args[4]), n, Sign.Plus, 1e-12);
            Check.That(res.Values.Length == 2 * n, "values length " + res.Values.Length);
            Fixtures.Close(res.Variances, r.Value, 10 * 1e-12 * r.Scale, "type1_1d_u");
            rows++;
        }

        BatchAgrees();
        return $"replay ok: {rows} fixture rows";
    }

    private static int Type3(int d, Row r, int prec, double eps)
    {
        double[] t = Fixtures.Nums(r.Args[1]);
        double[] p = Fixtures.Nums(r.Args[2]);
        double[] c = Fixtures.Nums(r.Args[3]);
        Sign s = Fixtures.Sign(r.Args[0]);
        double[] got;
        if (prec == 64)
        {
            got = d == 1 ? Transform.Nufft31D(p, c, t, s, eps) : d == 2 ? Transform.Nufft32D(p, c, t, s, eps) : Transform.Nufft33D(p, c, t, s, eps);
        }
        else
        {
            float[] fp = Fixtures.Floats(p);
            float[] fc = Fixtures.Floats(c);
            float[] ft = Fixtures.Floats(t);
            float fe = (float)eps;
            got = Fixtures.Widen(d == 1 ? Transform.Nufft31D(fp, fc, ft, s, fe) : d == 2 ? Transform.Nufft32D(fp, fc, ft, s, fe) : Transform.Nufft33D(fp, fc, ft, s, fe));
        }

        Fixtures.Close(got, r.Value, 10 * eps * r.Scale, $"type3_{d}d f{prec}");
        return 1;
    }

    private static int Grid(int d, int type, Row r, int prec, double eps)
    {
        long[] shape = Fixtures.Shape(r.Args[1]);
        double[] p = Fixtures.Nums(r.Args[2]);
        double[] c = Fixtures.Nums(r.Args[3]);
        Sign s = Fixtures.Sign(r.Args[0]);
        double[] got;
        if (prec == 64)
        {
            got = type == 1
                ? (d == 2 ? Transform.Nufft12D(p, c, shape, s, eps) : Transform.Nufft13D(p, c, shape, s, eps))
                : (d == 2 ? Transform.Nufft22D(p, c, shape, s, eps) : Transform.Nufft23D(p, c, shape, s, eps));
        }
        else
        {
            float[] fp = Fixtures.Floats(p);
            float[] fc = Fixtures.Floats(c);
            float fe = (float)eps;
            got = Fixtures.Widen(type == 1
                ? (d == 2 ? Transform.Nufft12D(fp, fc, shape, s, fe) : Transform.Nufft13D(fp, fc, shape, s, fe))
                : (d == 2 ? Transform.Nufft22D(fp, fc, shape, s, fe) : Transform.Nufft23D(fp, fc, shape, s, fe)));
        }

        Fixtures.Close(got, r.Value, 10 * eps * r.Scale, $"{r.Function} {d}d f{prec}");
        return 1;
    }

    // A batch of two equal vectors gives two copies of the single result (rising order).
    private static void BatchAgrees()
    {
        Row r = Fixtures.Rows("type1_1d")[0];
        double[] p = Fixtures.Nums(r.Args[2]);
        double[] c = Fixtures.Nums(r.Args[3]);
        long n = long.Parse(r.Args[1], System.Globalization.CultureInfo.InvariantCulture);
        double[] two = [.. c, .. c];
        double[] got = Transform.Nufft1Batch(p, two, n, 2, Sign.Minus, 1e-12, ModeOrder.Rising);
        double[] single = Transform.Nufft1(p, c, n, Sign.Minus, 1e-12);
        double tol = 100 * 1e-12 * r.Scale;
        Fixtures.Close(got[..single.Length], single, tol, "batch vector 0");
        Fixtures.Close(got[single.Length..], single, tol, "batch vector 1");
    }
}
