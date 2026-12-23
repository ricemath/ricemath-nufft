package com.ricemath.nufft;

import java.util.List;

/** Replays the fixtures of the repository through the Java methods. Run with main. */
public final class ReplayTest {
    private ReplayTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a result differs from a fixture
     */
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (int prec : new int[] {64, 32}) {
            double eps = prec == 64 ? 1e-12 : 1e-5;
            for (Fixtures.Row r : Fixtures.rows("type1_1d")) {
                double[] p = Fixtures.nums(r.args()[2]);
                double[] c = Fixtures.nums(r.args()[3]);
                long n = Long.parseLong(r.args()[1]);
                Sign s = Fixtures.sign(r.args()[0]);
                double[] got = prec == 64 ? Nufft.nufft1(p, c, n, s, eps)
                    : Fixtures.widen(Nufft.nufft1(Fixtures.floats(p), Fixtures.floats(c), n, s, (float) eps));
                Fixtures.close(got, r.value(), 10 * eps * r.scale(), "type1_1d f" + prec);
                rows++;
            }
            for (Fixtures.Row r : Fixtures.rows("type2_1d")) {
                double[] p = Fixtures.nums(r.args()[2]);
                double[] c = Fixtures.nums(r.args()[3]);
                Sign s = Fixtures.sign(r.args()[0]);
                double[] got = prec == 64 ? Nufft.nufft2(p, c, s, eps)
                    : Fixtures.widen(Nufft.nufft2(Fixtures.floats(p), Fixtures.floats(c), s, (float) eps));
                Fixtures.close(got, r.value(), 10 * eps * r.scale(), "type2_1d f" + prec);
                rows++;
            }
            for (int d = 2; d <= 3; d++) {
                for (Fixtures.Row r : Fixtures.rows("type1_" + d + "d")) {
                    rows += grid(d, 1, r, prec, eps);
                }
                for (Fixtures.Row r : Fixtures.rows("type2_" + d + "d")) {
                    rows += grid(d, 2, r, prec, eps);
                }
            }
            for (int d = 1; d <= 3; d++) {
                for (Fixtures.Row r : Fixtures.rows("type3_" + d + "d")) {
                    double[] t = Fixtures.nums(r.args()[1]);
                    double[] p = Fixtures.nums(r.args()[2]);
                    double[] c = Fixtures.nums(r.args()[3]);
                    Sign s = Fixtures.sign(r.args()[0]);
                    double[] got;
                    if (prec == 64) {
                        got = d == 1 ? Nufft.nufft31d(p, c, t, s, eps) : d == 2 ? Nufft.nufft32d(p, c, t, s, eps)
                            : Nufft.nufft33d(p, c, t, s, eps);
                    } else {
                        float[] fp = Fixtures.floats(p);
                        float[] fc = Fixtures.floats(c);
                        float[] ft = Fixtures.floats(t);
                        float fe = (float) eps;
                        got = Fixtures.widen(d == 1 ? Nufft.nufft31d(fp, fc, ft, s, fe)
                            : d == 2 ? Nufft.nufft32d(fp, fc, ft, s, fe) : Nufft.nufft33d(fp, fc, ft, s, fe));
                    }
                    Fixtures.close(got, r.value(), 10 * eps * r.scale(), "type3_" + d + "d f" + prec);
                    rows++;
                }
            }
        }
        for (Fixtures.Row r : Fixtures.rows("type1_1d")) {
            double[] got = Nufft.nudft1Direct(Fixtures.nums(r.args()[2]), Fixtures.nums(r.args()[3]),
                Long.parseLong(r.args()[1]), Fixtures.sign(r.args()[0]));
            Fixtures.close(got, r.value(), 10 * 1e-9 * r.scale(), "nudft1Direct");
            rows++;
        }
        for (Fixtures.Row r : Fixtures.rows("type2_1d")) {
            double[] got = Nufft.nudft2Direct(Fixtures.nums(r.args()[2]), Fixtures.nums(r.args()[3]),
                Fixtures.sign(r.args()[0]));
            Fixtures.close(got, r.value(), 10 * 1e-9 * r.scale(), "nudft2Direct");
            rows++;
        }
        for (Fixtures.Row r : Fixtures.rows("polar")) {
            double[] a = new double[5];
            for (int i = 0; i < 5; i++) {
                a[i] = Double.parseDouble(r.args()[i]);
            }
            PolarValue pv = Nufft.polar(a[0], a[1], a[2], a[3], a[4]);
            double[] got = {pv.amplitude(), pv.amplitudeStdDev(), pv.phase(), pv.phaseStdDev()};
            double[] tol = new double[4];
            for (int i = 0; i < 4; i++) {
                tol[i] = 1e-14 * (1 + Math.abs(r.value()[i]));
                if (Math.abs(got[i] - r.value()[i]) > tol[i]) {
                    throw new AssertionError("polar item " + i + ": " + got[i] + " vs " + r.value()[i]);
                }
            }
            rows++;
        }
        List<Fixtures.Row> us = Fixtures.rows("type1_1d_u");
        for (Fixtures.Row r : us) {
            int n = Integer.parseInt(r.args()[0]);
            WithVariance res = Nufft.nufft1U(Fixtures.nums(r.args()[1]), Fixtures.nums(r.args()[2]),
                Fixtures.nums(r.args()[3]), Fixtures.nums(r.args()[4]), n, Sign.PLUS, 1e-12);
            if (res.values().length != 2 * n) {
                throw new AssertionError("values length " + res.values().length);
            }
            Fixtures.close(res.variances(), r.value(), 10 * 1e-12 * r.scale(), "type1_1d_u");
            rows++;
        }
        batchAgrees();
        System.out.println("ReplayTest ok: " + rows + " fixture rows");
    }

    private static int grid(int d, int type, Fixtures.Row r, int prec, double eps) {
        long[] shape = Fixtures.shape(r.args()[1]);
        double[] p = Fixtures.nums(r.args()[2]);
        double[] c = Fixtures.nums(r.args()[3]);
        Sign s = Fixtures.sign(r.args()[0]);
        double[] got;
        if (prec == 64) {
            got = type == 1
                ? (d == 2 ? Nufft.nufft12d(p, c, shape, s, eps) : Nufft.nufft13d(p, c, shape, s, eps))
                : (d == 2 ? Nufft.nufft22d(p, c, shape, s, eps) : Nufft.nufft23d(p, c, shape, s, eps));
        } else {
            float[] fp = Fixtures.floats(p);
            float[] fc = Fixtures.floats(c);
            float fe = (float) eps;
            got = Fixtures.widen(type == 1
                ? (d == 2 ? Nufft.nufft12d(fp, fc, shape, s, fe) : Nufft.nufft13d(fp, fc, shape, s, fe))
                : (d == 2 ? Nufft.nufft22d(fp, fc, shape, s, fe) : Nufft.nufft23d(fp, fc, shape, s, fe)));
        }
        Fixtures.close(got, r.value(), 10 * eps * r.scale(), r.function() + " " + d + "d f" + prec);
        return 1;
    }

    /** A batch of two equal vectors gives two copies of the single result (rising order). */
    private static void batchAgrees() throws Exception {
        Fixtures.Row r = Fixtures.rows("type1_1d").get(0);
        double[] p = Fixtures.nums(r.args()[2]);
        double[] c = Fixtures.nums(r.args()[3]);
        long n = Long.parseLong(r.args()[1]);
        double[] two = new double[2 * c.length];
        System.arraycopy(c, 0, two, 0, c.length);
        System.arraycopy(c, 0, two, c.length, c.length);
        double[] got = Nufft.nufft1Batch(p, two, n, 2, Sign.MINUS, 1e-12, ModeOrder.RISING);
        double[] single = Nufft.nufft1(p, c, n, Sign.MINUS, 1e-12);
        double tol = 100 * 1e-12 * r.scale();
        double[] first = java.util.Arrays.copyOfRange(got, 0, single.length);
        double[] second = java.util.Arrays.copyOfRange(got, single.length, got.length);
        Fixtures.close(first, single, tol, "batch vector 0");
        Fixtures.close(second, single, tol, "batch vector 1");
    }
}
