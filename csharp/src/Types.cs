using System.Runtime.InteropServices;

namespace RiceMath.Nufft;

/// <summary>Sign of the exponent.</summary>
public enum Sign
{
    /// <summary>Exponent with a minus sign.</summary>
    Minus = 0,

    /// <summary>Exponent with a plus sign.</summary>
    Plus = 1,
}

/// <summary>Order of the modes in a batch result.</summary>
public enum ModeOrder
{
    /// <summary>From the most negative mode up.</summary>
    Rising = 0,

    /// <summary>Mode 0 first, then the positive modes, then the negative modes.</summary>
    Fft = 1,
}

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>A value is out of range or not finite.</summary>
    InvalidInput = 1,

    /// <summary>An array has the wrong length.</summary>
    Length = 2,

    /// <summary>A size is too large.</summary>
    Overflow = 3,

    /// <summary>A pointer was null.</summary>
    NullPointer = 4,

    /// <summary>An internal error.</summary>
    Internal = 5,
}

/// <summary>Values and their variances (triples: variance of re, variance of im, covariance).</summary>
/// <param name="Values">Complex values as pairs.</param>
/// <param name="Variances">Variances as triples.</param>
public readonly record struct WithVariance(double[] Values, double[] Variances);

/// <summary>Single precision form of <see cref="WithVariance"/>.</summary>
/// <param name="Values">Complex values as pairs.</param>
/// <param name="Variances">Variances as triples.</param>
public readonly record struct WithVarianceF32(float[] Values, float[] Variances);

/// <summary>Amplitude and phase with their standard deviations.</summary>
/// <param name="Amplitude">Amplitude.</param>
/// <param name="AmplitudeStdDev">Standard deviation of the amplitude.</param>
/// <param name="Phase">Phase in radians.</param>
/// <param name="PhaseStdDev">Standard deviation of the phase.</param>
public readonly record struct PolarValue(double Amplitude, double AmplitudeStdDev, double Phase, double PhaseStdDev);

/// <summary>Single precision form of <see cref="PolarValue"/>.</summary>
/// <param name="Amplitude">Amplitude.</param>
/// <param name="AmplitudeStdDev">Standard deviation of the amplitude.</param>
/// <param name="Phase">Phase in radians.</param>
/// <param name="PhaseStdDev">Standard deviation of the phase.</param>
public readonly record struct PolarValueF32(float Amplitude, float AmplitudeStdDev, float Phase, float PhaseStdDev);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeError
{
    public int Kind;
    public fixed byte Name[32];
    public fixed byte Reason[64];
    public ulong Expected;
    public ulong Found;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeComplex(double re, double im)
{
    public double Re = re;
    public double Im = im;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeComplexVariance(double re, double im, double covariance)
{
    public double Re = re;
    public double Im = im;
    public double Covariance = covariance;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativePolar
{
    public double Amplitude;
    public double AmplitudeStdDev;
    public double Phase;
    public double PhaseStdDev;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeComplexF32(float re, float im)
{
    public float Re = re;
    public float Im = im;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeComplexVarianceF32(float re, float im, float covariance)
{
    public float Re = re;
    public float Im = im;
    public float Covariance = covariance;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativePolarF32
{
    public float Amplitude;
    public float AmplitudeStdDev;
    public float Phase;
    public float PhaseStdDev;
}
