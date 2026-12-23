package com.ricemath.nufft;

/**
 * Values and their variances, in single precision.
 *
 * @param values complex values as pairs (real part, imaginary part)
 * @param variances triples (variance of the real part, variance of the imaginary part, covariance)
 */
public record WithVarianceF32(float[] values, float[] variances) {
}
