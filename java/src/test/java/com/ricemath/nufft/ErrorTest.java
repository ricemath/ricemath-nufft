package com.ricemath.nufft;

/** Checks that rejected input gives a Java exception and does not stop the process. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static NufftException expect(Runnable r) {
        try {
            r.run();
        } catch (NufftException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    private static void need(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double[] p = {0.5};
        double[] c = {1.0, 0.0};
        NufftException e = expect(() -> Nufft.nufft1(p, c, 4, Sign.MINUS, 1e-30));
        need(e.kind() == ErrorKind.INVALID_INPUT && e.argument().equals("eps"), "eps: " + e);
        e = expect(() -> Nufft.nudft1Direct(new double[] {0.5, 0.6}, c, 4, Sign.PLUS));
        need(e.kind() == ErrorKind.LENGTH && e.argument().equals("strengths"), "length: " + e);
        need(e.expected() != e.found(), "expected and found differ: " + e.expected() + " " + e.found());
        e = expect(() -> Nufft.nufft1(new double[] {Double.NaN}, c, 4, Sign.PLUS, 1e-9));
        need(e.kind() == ErrorKind.INVALID_INPUT && e.argument().equals("points"), "nan: " + e);
        e = expect(() -> Nufft.nufft1(p, new double[] {1.0}, 4, Sign.PLUS, 1e-9));
        need(e.kind() == ErrorKind.LENGTH, "odd complex array: " + e);
        e = expect(() -> Nufft.nufft12d(p, c, new long[] {0, 4}, Sign.PLUS, 1e-9));
        need(e.kind() == ErrorKind.INVALID_INPUT || e.kind() == ErrorKind.LENGTH, "zero axis: " + e);
        e = expect(() -> Nufft.nufft1Batch(p, c, 4, 0, Sign.PLUS, 1e-9, ModeOrder.FFT));
        need(e.argument().equals("count"), "count: " + e);
        // The process still works after errors.
        need(Nufft.nufft1(p, c, 4, Sign.PLUS, 1e-9).length == 8, "call after errors");
        System.out.println("ErrorTest ok: " + e.kind() + " " + e.argument());
    }
}
