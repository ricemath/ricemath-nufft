package com.ricemath.nufft;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * Non-uniform fast Fourier transforms. Written by java/tools/gen_java.py from the C header.
 * Each method calls one function of the C library. Each call uses its own confined arena, so the
 * methods are safe to call from many threads.
 */
public final class Nufft {
    private Nufft() {
    }

    /**
     * Calls rm_nufft_nudft1_direct.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nudft1Direct(double[] points, double[] strengths, long nModes, Sign sign) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment out = a.allocate(Native.bytes(nModes, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nudft1_direct", sPoints, nPoints, sStrengths, nStrengths, sign.code, out, nModes, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nudft1_direct_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nudft1DirectU(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, long nModes, Sign sign) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nModes, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nModes, 24), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nudft1_direct_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sign.code, out, nModes, variance, nModes, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Calls rm_nufft_nudft2_direct.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param sign sign of the exponent
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nudft2Direct(double[] points, double[] modes, Sign sign) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nudft2_direct", sPoints, nPoints, sModes, nModes, sign.code, out, nPoints, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Number of complex scratch cells that a transform with n modes needs. Calls rm_nufft_scratch_len.
     *
     * @param n number of modes
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long scratchLen(long n, double eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_scratch_len", n, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft1.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft1(double[] points, double[] strengths, long nModes, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment out = a.allocate(Native.bytes(nModes, 16), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", nModes, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1", sPoints, nPoints, sStrengths, nStrengths, sign.code, eps, out, nModes, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft2.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft2(double[] points, double[] modes, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 16), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", nModes, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2", sPoints, nPoints, sModes, nModes, sign.code, eps, out, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft1_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft1U(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, long nModes, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nModes, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nModes, 24), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", 2 * nModes + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sign.code, eps, out, nModes, variance, nModes, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Calls rm_nufft_nufft2_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft2U(double[] points, double[] modes, double[] stdStrengths, double[] stdPoints, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 24), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", 2 * nModes + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_u", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sign.code, eps, out, nPoints, variance, nPoints, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Converts a complex value and its variance to amplitude and phase. Calls rm_nufft_polar.
     *
     * @param re real part of the value
     * @param im imaginary part of the value
     * @param varRe variance of the real part
     * @param varIm variance of the imaginary part
     * @param covariance covariance of the real and imaginary parts
     * @return amplitude and phase with their standard deviations
     */
    public static PolarValue polar(double re, double im, double varRe, double varIm, double covariance) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(32, 8);
            MemorySegment err = Native.errorSegment(a);
            MemorySegment v = a.allocate(16, 8);
            v.set(ValueLayout.JAVA_DOUBLE, 0, re);
            v.set(ValueLayout.JAVA_DOUBLE, 8, im);
            MemorySegment c = a.allocate(24, 8);
            c.set(ValueLayout.JAVA_DOUBLE, 0, varRe);
            c.set(ValueLayout.JAVA_DOUBLE, 8, varIm);
            c.set(ValueLayout.JAVA_DOUBLE, 16, covariance);
            Native.check(Native.call("rm_nufft_polar", v, c, out, err), err);
            return new PolarValue(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8),
                out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }

    /**
     * Calls rm_nufft_nudft1_direct_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nudft1Direct(float[] points, float[] strengths, long nModes, Sign sign) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment out = a.allocate(Native.bytes(nModes, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nudft1_direct_f32", sPoints, nPoints, sStrengths, nStrengths, sign.code, out, nModes, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nudft1_direct_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nudft1DirectU(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, long nModes, Sign sign) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nModes, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nModes, 12), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nudft1_direct_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sign.code, out, nModes, variance, nModes, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Calls rm_nufft_nudft2_direct_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param sign sign of the exponent
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nudft2Direct(float[] points, float[] modes, Sign sign) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nudft2_direct_f32", sPoints, nPoints, sModes, nModes, sign.code, out, nPoints, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Number of complex scratch cells that a transform with n modes needs. Calls rm_nufft_scratch_len_f32.
     *
     * @param n number of modes
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long scratchLen(long n, float eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_scratch_len_f32", n, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft1_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft1(float[] points, float[] strengths, long nModes, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment out = a.allocate(Native.bytes(nModes, 8), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", nModes, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_f32", sPoints, nPoints, sStrengths, nStrengths, sign.code, eps, out, nModes, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft2_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft2(float[] points, float[] modes, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 1, "points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 8), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", nModes, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_f32", sPoints, nPoints, sModes, nModes, sign.code, eps, out, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft1_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param nModes number of modes
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft1U(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, long nModes, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nModes, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nModes, 12), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", 2 * nModes + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sign.code, eps, out, nModes, variance, nModes, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Calls rm_nufft_nufft2_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft2U(float[] points, float[] modes, float[] stdStrengths, float[] stdPoints, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 12), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", 2 * nModes + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_u_f32", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sign.code, eps, out, nPoints, variance, nPoints, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Converts a complex value and its variance to amplitude and phase. Calls rm_nufft_polar_f32.
     *
     * @param re real part of the value
     * @param im imaginary part of the value
     * @param varRe variance of the real part
     * @param varIm variance of the imaginary part
     * @param covariance covariance of the real and imaginary parts
     * @return amplitude and phase with their standard deviations
     */
    public static PolarValueF32 polar(float re, float im, float varRe, float varIm, float covariance) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(16, 8);
            MemorySegment err = Native.errorSegment(a);
            MemorySegment v = a.allocate(8, 8);
            v.set(ValueLayout.JAVA_FLOAT, 0, re);
            v.set(ValueLayout.JAVA_FLOAT, 4, im);
            MemorySegment c = a.allocate(12, 8);
            c.set(ValueLayout.JAVA_FLOAT, 0, varRe);
            c.set(ValueLayout.JAVA_FLOAT, 4, varIm);
            c.set(ValueLayout.JAVA_FLOAT, 8, covariance);
            Native.check(Native.call("rm_nufft_polar_f32", v, c, out, err), err);
            return new PolarValueF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4),
                out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12));
        }
    }

    /**
     * Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_2d.
     *
     * @param shape number of modes on each axis
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long gridScratchLen2d(long[] shape, double eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            Native.requireLength(shape, 2, "shape");
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            Native.check(Native.call("rm_nufft_grid_scratch_len_2d", sShape, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft1_2d.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft12d(double[] points, double[] strengths, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 2, "points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 16), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_2d", sPoints, nPoints, sStrengths, nStrengths, sShape, sign.code, eps, out, cells, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft2_2d.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft22d(double[] points, double[] modes, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 2, "points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 16), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_2d", sPoints, nPoints, sModes, nModes, sShape, sign.code, eps, out, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft1_2d_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft12dU(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nStdPoints = Native.rows(stdPoints, 2, "std_points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(cells, 24), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_2d_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, cells, variance, cells, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Calls rm_nufft_nufft2_2d_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft22dU(double[] points, double[] modes, double[] stdStrengths, double[] stdPoints, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nStdPoints = Native.rows(stdPoints, 2, "std_points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 24), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_2d_u", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, nPoints, variance, nPoints, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_2d_f32.
     *
     * @param shape number of modes on each axis
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long gridScratchLen2d(long[] shape, float eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            Native.requireLength(shape, 2, "shape");
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            Native.check(Native.call("rm_nufft_grid_scratch_len_2d_f32", sShape, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft1_2d_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft12d(float[] points, float[] strengths, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 2, "points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 8), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_2d_f32", sPoints, nPoints, sStrengths, nStrengths, sShape, sign.code, eps, out, cells, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft2_2d_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft22d(float[] points, float[] modes, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 2, "points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 8), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_2d_f32", sPoints, nPoints, sModes, nModes, sShape, sign.code, eps, out, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft1_2d_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft12dU(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nStdPoints = Native.rows(stdPoints, 2, "std_points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(cells, 12), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_2d_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, cells, variance, cells, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Calls rm_nufft_nufft2_2d_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft22dU(float[] points, float[] modes, float[] stdStrengths, float[] stdPoints, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nStdPoints = Native.rows(stdPoints, 2, "std_points");
            Native.requireLength(shape, 2, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 12), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_2d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_2d_u_f32", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, nPoints, variance, nPoints, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_3d.
     *
     * @param shape number of modes on each axis
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long gridScratchLen3d(long[] shape, double eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            Native.requireLength(shape, 3, "shape");
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            Native.check(Native.call("rm_nufft_grid_scratch_len_3d", sShape, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft1_3d.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft13d(double[] points, double[] strengths, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 3, "points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 16), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_3d", sPoints, nPoints, sStrengths, nStrengths, sShape, sign.code, eps, out, cells, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft2_3d.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft23d(double[] points, double[] modes, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 3, "points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 16), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_3d", sPoints, nPoints, sModes, nModes, sShape, sign.code, eps, out, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft1_3d_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft13dU(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nStdPoints = Native.rows(stdPoints, 3, "std_points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(cells, 24), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_3d_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, cells, variance, cells, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Calls rm_nufft_nufft2_3d_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft23dU(double[] points, double[] modes, double[] stdStrengths, double[] stdPoints, long[] shape, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nStdPoints = Native.rows(stdPoints, 3, "std_points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 24), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_3d_u", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, nPoints, variance, nPoints, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_3d_f32.
     *
     * @param shape number of modes on each axis
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long gridScratchLen3d(long[] shape, float eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            Native.requireLength(shape, 3, "shape");
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            Native.check(Native.call("rm_nufft_grid_scratch_len_3d_f32", sShape, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft1_3d_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft13d(float[] points, float[] strengths, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 3, "points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 8), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_3d_f32", sPoints, nPoints, sStrengths, nStrengths, sShape, sign.code, eps, out, cells, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft2_3d_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft23d(float[] points, float[] modes, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 3, "points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 8), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_3d_f32", sPoints, nPoints, sModes, nModes, sShape, sign.code, eps, out, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft1_3d_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft13dU(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nStdPoints = Native.rows(stdPoints, 3, "std_points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(cells, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(cells, 12), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_3d_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, cells, variance, cells, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Calls rm_nufft_nufft2_3d_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param shape number of modes on each axis
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft23dU(float[] points, float[] modes, float[] stdStrengths, float[] stdPoints, long[] shape, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nStdPoints = Native.rows(stdPoints, 3, "std_points");
            Native.requireLength(shape, 3, "shape");
            long cells = Native.product(shape);
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
            MemorySegment out = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 12), 8);
            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_3d_f32", sShape, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_3d_u_f32", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sShape, sign.code, eps, out, nPoints, variance, nPoints, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_1d.
     *
     * @param points point rows, in radians
     * @param targets target frequency rows
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long nufft3ScratchLen1d(double[] points, double[] targets, double eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            long nPoints = Native.rows(points, 1, "points");
            long nTargets = Native.rows(targets, 1, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            Native.check(Native.call("rm_nufft_nufft3_scratch_len_1d", sPoints, nPoints, sTargets, nTargets, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft3_1d.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft31d(double[] points, double[] strengths, double[] targets, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nTargets = Native.rows(targets, 1, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 16), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_1d", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_1d", sPoints, nPoints, sStrengths, nStrengths, sTargets, nTargets, sign.code, eps, out, nTargets, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft3_1d_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft31dU(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, double[] targets, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            long nTargets = Native.rows(targets, 1, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nTargets, 24), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_1d", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_1d_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sTargets, nTargets, sign.code, eps, out, nTargets, variance, nTargets, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_1d_f32.
     *
     * @param points point rows, in radians
     * @param targets target frequency rows
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long nufft3ScratchLen1d(float[] points, float[] targets, float eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            long nPoints = Native.rows(points, 1, "points");
            long nTargets = Native.rows(targets, 1, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            Native.check(Native.call("rm_nufft_nufft3_scratch_len_1d_f32", sPoints, nPoints, sTargets, nTargets, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft3_1d_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft31d(float[] points, float[] strengths, float[] targets, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nTargets = Native.rows(targets, 1, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 8), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_1d_f32", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_1d_f32", sPoints, nPoints, sStrengths, nStrengths, sTargets, nTargets, sign.code, eps, out, nTargets, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft3_1d_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft31dU(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, float[] targets, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            long nTargets = Native.rows(targets, 1, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nTargets, 12), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_1d_f32", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_1d_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sTargets, nTargets, sign.code, eps, out, nTargets, variance, nTargets, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_2d.
     *
     * @param points point rows, in radians
     * @param targets target frequency rows
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long nufft3ScratchLen2d(double[] points, double[] targets, double eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            long nPoints = Native.rows(points, 2, "points");
            long nTargets = Native.rows(targets, 2, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            Native.check(Native.call("rm_nufft_nufft3_scratch_len_2d", sPoints, nPoints, sTargets, nTargets, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft3_2d.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft32d(double[] points, double[] strengths, double[] targets, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nTargets = Native.rows(targets, 2, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 16), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_2d", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_2d", sPoints, nPoints, sStrengths, nStrengths, sTargets, nTargets, sign.code, eps, out, nTargets, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft3_2d_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft32dU(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, double[] targets, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nStdPoints = Native.rows(stdPoints, 2, "std_points");
            long nTargets = Native.rows(targets, 2, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nTargets, 24), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_2d", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_2d_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sTargets, nTargets, sign.code, eps, out, nTargets, variance, nTargets, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_2d_f32.
     *
     * @param points point rows, in radians
     * @param targets target frequency rows
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long nufft3ScratchLen2d(float[] points, float[] targets, float eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            long nPoints = Native.rows(points, 2, "points");
            long nTargets = Native.rows(targets, 2, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            Native.check(Native.call("rm_nufft_nufft3_scratch_len_2d_f32", sPoints, nPoints, sTargets, nTargets, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft3_2d_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft32d(float[] points, float[] strengths, float[] targets, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nTargets = Native.rows(targets, 2, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 8), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_2d_f32", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_2d_f32", sPoints, nPoints, sStrengths, nStrengths, sTargets, nTargets, sign.code, eps, out, nTargets, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft3_2d_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 2 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft32dU(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, float[] targets, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 2, "points");
            long nStdPoints = Native.rows(stdPoints, 2, "std_points");
            long nTargets = Native.rows(targets, 2, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nTargets, 12), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_2d_f32", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_2d_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sTargets, nTargets, sign.code, eps, out, nTargets, variance, nTargets, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_3d.
     *
     * @param points point rows, in radians
     * @param targets target frequency rows
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long nufft3ScratchLen3d(double[] points, double[] targets, double eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            long nPoints = Native.rows(points, 3, "points");
            long nTargets = Native.rows(targets, 3, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            Native.check(Native.call("rm_nufft_nufft3_scratch_len_3d", sPoints, nPoints, sTargets, nTargets, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft3_3d.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft33d(double[] points, double[] strengths, double[] targets, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nTargets = Native.rows(targets, 3, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 16), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_3d", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_3d", sPoints, nPoints, sStrengths, nStrengths, sTargets, nTargets, sign.code, eps, out, nTargets, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft3_3d_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft33dU(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, double[] targets, Sign sign, double eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nStdPoints = Native.rows(stdPoints, 3, "std_points");
            long nTargets = Native.rows(targets, 3, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_DOUBLE, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nTargets, 24), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_3d", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_3d_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sTargets, nTargets, sign.code, eps, out, nTargets, variance, nTargets, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_3d_f32.
     *
     * @param points point rows, in radians
     * @param targets target frequency rows
     * @param eps tolerance
     * @return the number of complex cells
     */
    public static long nufft3ScratchLen3d(float[] points, float[] targets, float eps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
            long nPoints = Native.rows(points, 3, "points");
            long nTargets = Native.rows(targets, 3, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            Native.check(Native.call("rm_nufft_nufft3_scratch_len_3d_f32", sPoints, nPoints, sTargets, nTargets, eps, out, err), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Calls rm_nufft_nufft3_3d_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft33d(float[] points, float[] strengths, float[] targets, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nTargets = Native.rows(targets, 3, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 8), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_3d_f32", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_3d_f32", sPoints, nPoints, sStrengths, nStrengths, sTargets, nTargets, sign.code, eps, out, nTargets, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft3_3d_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 3 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param targets target frequency rows
     * @param sign sign of the exponent
     * @param eps tolerance
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft33dU(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, float[] targets, Sign sign, float eps) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 3, "points");
            long nStdPoints = Native.rows(stdPoints, 3, "std_points");
            long nTargets = Native.rows(targets, 3, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_FLOAT, targets);
            MemorySegment out = a.allocate(Native.bytes(nTargets, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nTargets, 12), 8);
            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_3d_f32", sPoints, nPoints, sTargets, nTargets, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft3_3d_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, sTargets, nTargets, sign.code, eps, out, nTargets, variance, nTargets, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Calls rm_nufft_nufft1_batch.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param nModes number of modes
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft1Batch(double[] points, double[] strengths, long nModes, long count, Sign sign, double eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            Native.requirePositive(count, "count");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment out = a.allocate(Native.bytes(nModes * count, 16), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", nModes, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_batch", sPoints, nPoints, sStrengths, nStrengths, count, sign.code, eps, modeOrder.code, out, nModes * count, orderBuf, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft2_batch.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static double[] nufft2Batch(double[] points, double[] modes, long count, Sign sign, double eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 1, "points");
            Native.requirePositive(count, "count");
            Native.requireDivisible(nModes, count, "modes");
            long mPer = nModes / count;
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment out = a.allocate(Native.bytes(nPoints * count, 16), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", mPer, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_batch", sPoints, nPoints, sModes, nModes, count, sign.code, eps, modeOrder.code, out, nPoints * count, orderBuf, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls rm_nufft_nufft1_batch_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param nModes number of modes
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft1BatchU(double[] points, double[] strengths, double[] stdStrengths, double[] stdPoints, long nModes, long count, Sign sign, double eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            Native.requirePositive(count, "count");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nModes * count, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nModes, 24), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", 2 * nModes + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_batch_u", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, count, sign.code, eps, modeOrder.code, out, nModes * count, variance, nModes, orderBuf, nPoints, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Calls rm_nufft_nufft2_batch_u.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVariance nufft2BatchU(double[] points, double[] modes, double[] stdStrengths, double[] stdPoints, long count, Sign sign, double eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            Native.requirePositive(count, "count");
            Native.requireDivisible(nModes, count, "modes");
            long mPer = nModes / count;
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_DOUBLE, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nPoints * count, 16), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 24), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len", 2 * mPer + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 16), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_batch_u", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, count, sign.code, eps, modeOrder.code, out, nPoints * count, variance, nPoints, orderBuf, nPoints, scratch, nScratch, err), err);
            return new WithVariance(out.toArray(ValueLayout.JAVA_DOUBLE), variance.toArray(ValueLayout.JAVA_DOUBLE));
        }
    }

    /**
     * Calls rm_nufft_nufft1_batch_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param nModes number of modes
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft1Batch(float[] points, float[] strengths, long nModes, long count, Sign sign, float eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nPoints = Native.rows(points, 1, "points");
            Native.requirePositive(count, "count");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment out = a.allocate(Native.bytes(nModes * count, 8), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", nModes, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_batch_f32", sPoints, nPoints, sStrengths, nStrengths, count, sign.code, eps, modeOrder.code, out, nModes * count, orderBuf, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft2_batch_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result
     * @throws NufftException when the C library rejects an input
     */
    public static float[] nufft2Batch(float[] points, float[] modes, long count, Sign sign, float eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nPoints = Native.rows(points, 1, "points");
            Native.requirePositive(count, "count");
            Native.requireDivisible(nModes, count, "modes");
            long mPer = nModes / count;
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment out = a.allocate(Native.bytes(nPoints * count, 8), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", mPer, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_batch_f32", sPoints, nPoints, sModes, nModes, count, sign.code, eps, modeOrder.code, out, nPoints * count, orderBuf, nPoints, scratch, nScratch, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Calls rm_nufft_nufft1_batch_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param strengths complex strengths, one pair per point
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param nModes number of modes
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft1BatchU(float[] points, float[] strengths, float[] stdStrengths, float[] stdPoints, long nModes, long count, Sign sign, float eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nStrengths = Native.pairs(strengths, "strengths");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            Native.requirePositive(count, "count");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, strengths);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nModes * count, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nModes, 12), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", 2 * nModes + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft1_batch_u_f32", sPoints, nPoints, sStrengths, nStrengths, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, count, sign.code, eps, modeOrder.code, out, nModes * count, variance, nModes, orderBuf, nPoints, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }

    /**
     * Calls rm_nufft_nufft2_batch_u_f32.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * 1 value(s).
     *
     * @param points point rows, in radians
     * @param modes complex modes, one pair per mode
     * @param stdStrengths standard deviations of the complex values, as pairs
     * @param stdPoints standard deviations of the point coordinates
     * @param count number of vectors
     * @param sign sign of the exponent
     * @param eps tolerance
     * @param modeOrder order of the modes
     * @return the result and its variances
     * @throws NufftException when the C library rejects an input
     */
    public static WithVarianceF32 nufft2BatchU(float[] points, float[] modes, float[] stdStrengths, float[] stdPoints, long count, Sign sign, float eps, ModeOrder modeOrder) {
        try (Arena a = Arena.ofConfined()) {
            long nModes = Native.pairs(modes, "modes");
            long nStdStrengths = Native.pairs(stdStrengths, "std_strengths");
            long nPoints = Native.rows(points, 1, "points");
            long nStdPoints = Native.rows(stdPoints, 1, "std_points");
            Native.requirePositive(count, "count");
            Native.requireDivisible(nModes, count, "modes");
            long mPer = nModes / count;
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, points);
            MemorySegment sModes = a.allocateFrom(ValueLayout.JAVA_FLOAT, modes);
            MemorySegment sStdStrengths = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdStrengths);
            MemorySegment sStdPoints = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdPoints);
            MemorySegment out = a.allocate(Native.bytes(nPoints * count, 8), 8);
            MemorySegment variance = a.allocate(Native.bytes(nPoints, 12), 8);
            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len_f32", 2 * mPer + 1, eps);
            MemorySegment scratch = a.allocate(Native.bytes(nScratch, 8), 8);
            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);
            MemorySegment err = Native.errorSegment(a);
            Native.check(Native.call("rm_nufft_nufft2_batch_u_f32", sPoints, nPoints, sModes, nModes, sStdStrengths, nStdStrengths, sStdPoints, nStdPoints, count, sign.code, eps, modeOrder.code, out, nPoints * count, variance, nPoints, orderBuf, nPoints, scratch, nScratch, err), err);
            return new WithVarianceF32(out.toArray(ValueLayout.JAVA_FLOAT), variance.toArray(ValueLayout.JAVA_FLOAT));
        }
    }
}
