package nufft

// ComplexVariance holds the variances of the two parts of a complex value and
// their covariance. It is the Rust ComplexVariance. The zero value is no
// uncertainty.
type ComplexVariance[T Float] struct {
	// Re is the variance of the real part.
	Re T
	// Im is the variance of the imaginary part.
	Im T
	// Covariance is the covariance of the real and the imaginary part.
	Covariance T
}

// Polar holds an amplitude and a phase with their standard uncertainties. It
// is the Rust Polar.
type Polar[T Float] struct {
	// Amplitude is the absolute value.
	Amplitude T
	// AmplitudeStdDev is the standard uncertainty of Amplitude.
	AmplitudeStdDev T
	// Phase is the angle in radians, from -pi to pi.
	Phase T
	// PhaseStdDev is the standard uncertainty of Phase in radians.
	PhaseStdDev T
}

// NewPolar turns a complex result and its variance into an amplitude and a
// phase, each with its standard uncertainty (the Rust function polar). It is
// the first derivative: amplitude = hypot(re, im), phase = atan2(im, re).
// The units are those of value (amplitude) and radians (phase).
//
// It returns an *InvalidInputError when value or variance is not finite, when a
// variance is negative, and when value is zero within its uncertainty: its
// squared amplitude is not above the largest variance in any direction, so the
// phase has no meaning.
func NewPolar[T Float](value Complex[T], variance ComplexVariance[T]) (Polar[T], error) {
	re, im, cov := variance.Re, variance.Im, variance.Covariance
	if !(isFinite(value.Re) && isFinite(value.Im)) {
		return Polar[T]{}, &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	if !(isFinite(re) && re >= 0 && isFinite(im) && im >= 0 && isFinite(cov)) {
		return Polar[T]{}, &InvalidInputError{Name: "variance", Reason: "must be finite and not negative"}
	}
	half := fromF64[T](0.5)
	largest := T((re+im)*half) + hypot(T((re-im)*half), cov)
	amplitude := hypot(value.Re, value.Im)
	if T(amplitude*amplitude) <= largest {
		return Polar[T]{}, &InvalidInputError{Name: "value", Reason: "is zero within its uncertainty"}
	}
	c, s := value.Re/amplitude, value.Im/amplitude
	cross := T(T(T(c*s)*cov) * fromF64[T](2.0))
	along := T(T(c*c)*re) + T(T(s*s)*im) + cross
	across := T(T(s*s)*re) + T(T(c*c)*im) - cross
	return Polar[T]{
		Amplitude:       amplitude,
		AmplitudeStdDev: root(along),
		Phase:           atan2(value.Im, value.Re),
		PhaseStdDev:     root(across) / amplitude,
	}, nil
}

// root is the square root of v, or 0 when v is not above 0.
func root[T Float](v T) T {
	if v > 0 {
		return sqrt(v)
	}
	return 0
}
