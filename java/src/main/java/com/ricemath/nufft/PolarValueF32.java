package com.ricemath.nufft;

/**
 * Amplitude and phase with their standard deviations, in single precision.
 *
 * @param amplitude the amplitude
 * @param amplitudeStdDev the standard deviation of the amplitude
 * @param phase the phase in radians
 * @param phaseStdDev the standard deviation of the phase
 */
public record PolarValueF32(float amplitude, float amplitudeStdDev, float phase, float phaseStdDev) {
}
