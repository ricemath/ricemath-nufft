package com.ricemath.nufft;

/**
 * Amplitude and phase with their standard deviations.
 *
 * @param amplitude the amplitude
 * @param amplitudeStdDev the standard deviation of the amplitude
 * @param phase the phase in radians
 * @param phaseStdDev the standard deviation of the phase
 */
public record PolarValue(double amplitude, double amplitudeStdDev, double phase, double phaseStdDev) {
}
