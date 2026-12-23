package nufft

import "math"

// transform is the in-place radix-two Fourier sum of the Rust function
// fft::transform. It needs a power-of-two length, which the caller checks.
// Neither sign divides by the length.
func transform[T Float](values []Complex[T], sign Sign) {
	n := len(values)
	reversed := 0
	for i := 1; i < n; i++ {
		bit := n / 2
		for bit != 0 && reversed&bit != 0 {
			reversed ^= bit
			bit /= 2
		}
		reversed ^= bit
		if i < reversed {
			values[i], values[reversed] = values[reversed], values[i]
		}
	}
	direction := -1.0
	if sign == SignPlus {
		direction = 1.0
	}
	for width := 2; width <= n; width *= 2 {
		butterflies(values, width, direction)
	}
}

// butterflies runs one stage of transform for blocks of the given width.
func butterflies[T Float](values []Complex[T], width int, direction float64) {
	half := width / 2
	denom := float64(width)
	for j := 0; j < half; j++ {
		angle := float64(float64(direction*(math.Pi*2))*float64(j)) / denom
		sine, cosine := math.Sincos(angle)
		twiddle := NewComplex(fromF64[T](cosine), fromF64[T](sine))
		for start := 0; start+width <= len(values); start += width {
			a, b := start+j, start+half+j
			turned := values[b].Mul(twiddle)
			first := values[a]
			values[a] = first.Add(turned)
			values[b] = first.Sub(turned)
		}
	}
}
