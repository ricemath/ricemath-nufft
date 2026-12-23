package com.ricemath.nufft;

/** The example of java/README.md. */
public final class Example {
    private Example() {
    }

    /**
     * Runs the example.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double[] points = {0.0, Math.PI / 2};
        double[] strengths = {1.0, 0.0, 0.0, 1.0}; // 1 and i
        double[] modes = Nufft.nufft1(points, strengths, 3, Sign.PLUS, 1e-9);
        for (int k = 0; k < 3; k++) {
            System.out.printf("mode %d: %.6f %.6f%n", k - 1, Math.round(modes[2 * k] * 1e6) / 1e6,
                Math.round(modes[2 * k + 1] * 1e6) / 1e6);
        }
        try {
            Nufft.nufft1(points, strengths, 3, Sign.PLUS, 5.0);
        } catch (NufftException e) {
            System.out.println(e.kind() + " " + e.argument() + ": " + e.reason());
        }
    }
}
