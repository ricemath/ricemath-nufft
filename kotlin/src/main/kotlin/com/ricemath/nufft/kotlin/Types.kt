package com.ricemath.nufft.kotlin

/** The sign of the exponent: [MINUS] or [PLUS]. Same type as the Java enum. */
typealias Sign = com.ricemath.nufft.Sign

/** The order of the modes in a batch result: `RISING` or `FFT`. Same type as the Java enum. */
typealias ModeOrder = com.ricemath.nufft.ModeOrder

/** The kind of an error: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`. */
typealias ErrorKind = com.ricemath.nufft.ErrorKind

/**
 * The exception for a bad input. It has `kind()`, `argument()`, `reason()`, `expected()` and `found()`.
 * Same type as the Java exception.
 */
typealias NufftException = com.ricemath.nufft.NufftException

/**
 * A result with variances, in `Double`.
 *
 * @property values the complex values, as pairs
 * @property variances the variances, as triples (variance of the real part, variance of the imaginary part, covariance)
 */
data class WithVariance(val values: DoubleArray, val variances: DoubleArray)

/**
 * A result with variances, in `Float`.
 *
 * @property values the complex values, as pairs
 * @property variances the variances, as triples (variance of the real part, variance of the imaginary part, covariance)
 */
data class WithVarianceF32(val values: FloatArray, val variances: FloatArray)

/**
 * Amplitude and phase of a complex value, in `Double`.
 *
 * @property amplitude the amplitude
 * @property amplitudeStdDev the standard deviation of the amplitude
 * @property phase the phase in radians
 * @property phaseStdDev the standard deviation of the phase
 */
data class PolarValue(val amplitude: Double, val amplitudeStdDev: Double, val phase: Double, val phaseStdDev: Double)

/**
 * Amplitude and phase of a complex value, in `Float`.
 *
 * @property amplitude the amplitude
 * @property amplitudeStdDev the standard deviation of the amplitude
 * @property phase the phase in radians
 * @property phaseStdDev the standard deviation of the phase
 */
data class PolarValueF32(val amplitude: Float, val amplitudeStdDev: Float, val phase: Float, val phaseStdDev: Float)
