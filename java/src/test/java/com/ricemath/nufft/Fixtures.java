package com.ricemath.nufft;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Reads the rows of tests/fixtures/values.tsv. */
final class Fixtures {
    /** One row of the fixture file. */
    record Row(String function, String[] args, double[] value, double scale) {
    }

    private Fixtures() {
    }

    static List<Row> rows(String function) throws IOException {
        Path path = Path.of(System.getProperty("ricemath.nufft.fixtures", "tests/fixtures/values.tsv"));
        List<Row> out = new ArrayList<>();
        List<String> lines = Files.readAllLines(path);
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t", -1);
            if (f[0].equals(function)) {
                out.add(new Row(f[0], f[1].split(";", -1), nums(f[3]), f[4].isEmpty() ? 1.0 : Double.parseDouble(f[4])));
            }
        }
        if (out.isEmpty()) {
            throw new AssertionError("no fixture rows for " + function);
        }
        return out;
    }

    static double[] nums(String text) {
        if (text.isEmpty()) {
            return new double[0];
        }
        String[] p = text.split(",");
        double[] v = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = Double.parseDouble(p[i]);
        }
        return v;
    }

    static float[] floats(double[] v) {
        float[] f = new float[v.length];
        for (int i = 0; i < v.length; i++) {
            f[i] = (float) v[i];
        }
        return f;
    }

    static long[] shape(String text) {
        double[] v = nums(text);
        long[] s = new long[v.length];
        for (int i = 0; i < v.length; i++) {
            s[i] = (long) v[i];
        }
        return s;
    }

    static Sign sign(String text) {
        return text.equals("1") ? Sign.PLUS : Sign.MINUS;
    }

    static void close(double[] got, double[] expected, double tolerance, String what) {
        if (got.length != expected.length) {
            throw new AssertionError(what + ": length " + got.length + " instead of " + expected.length);
        }
        for (int i = 0; i < got.length; i++) {
            if (!(Math.abs(got[i] - expected[i]) <= tolerance)) {
                throw new AssertionError(what + ": item " + i + " is " + got[i] + ", expected "
                    + expected[i] + " within " + tolerance);
            }
        }
    }

    static double[] widen(float[] f) {
        double[] d = new double[f.length];
        for (int i = 0; i < f.length; i++) {
            d[i] = f[i];
        }
        return d;
    }
}
