package com.ricemath.nufft;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Runs the same transform on 4 threads and checks that every thread gets the same result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        Fixtures.Row r = Fixtures.rows("type1_1d").get(0);
        double[] p = Fixtures.nums(r.args()[2]);
        double[] c = Fixtures.nums(r.args()[3]);
        long n = Long.parseLong(r.args()[1]);
        Sign s = Fixtures.sign(r.args()[0]);
        double[] expected = Nufft.nufft1(p, c, n, s, 1e-12);
        ExecutorService pool = Executors.newFixedThreadPool(4);
        try {
            List<Future<Boolean>> all = new ArrayList<>();
            for (int t = 0; t < 4; t++) {
                Callable<Boolean> job = () -> {
                    for (int i = 0; i < 200; i++) {
                        double[] got = Nufft.nufft1(p, c, n, s, 1e-12);
                        if (!java.util.Arrays.equals(got, expected)) {
                            return false;
                        }
                    }
                    return true;
                };
                all.add(pool.submit(job));
            }
            for (Future<Boolean> f : all) {
                if (!f.get()) {
                    throw new AssertionError("a thread got another result");
                }
            }
        } finally {
            pool.shutdown();
        }
        System.out.println("ThreadTest ok: 4 threads");
    }
}
