using System.Runtime.InteropServices;

namespace RiceMath.Nufft;

internal static unsafe partial class Native
{
    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_polar(NativeComplex value, NativeComplexVariance variance, NativePolar* output, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_polar_f32(NativeComplexF32 value, NativeComplexVarianceF32 variance, NativePolarF32* output, NativeError* error);
}

public static unsafe partial class Transform
{
    /// <summary>Converts a complex value and its variance to amplitude and phase. Calls rm_nufft_polar.</summary>
    /// <param name="re">Real part of the value.</param>
    /// <param name="im">Imaginary part of the value.</param>
    /// <param name="varRe">Variance of the real part.</param>
    /// <param name="varIm">Variance of the imaginary part.</param>
    /// <param name="covariance">Covariance of the real and imaginary parts.</param>
    /// <returns>Amplitude and phase with their standard deviations.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static PolarValue Polar(double re, double im, double varRe, double varIm, double covariance)
    {
        NativePolar result = default;
        NativeError err = default;
        Native.Check(Native.rm_nufft_polar(new NativeComplex(re, im), new NativeComplexVariance(varRe, varIm, covariance), &result, &err), &err);
        return new PolarValue(result.Amplitude, result.AmplitudeStdDev, result.Phase, result.PhaseStdDev);
    }

    /// <summary>Single precision form of <see cref="Polar(double, double, double, double, double)"/>. Calls rm_nufft_polar_f32.</summary>
    /// <param name="re">Real part of the value.</param>
    /// <param name="im">Imaginary part of the value.</param>
    /// <param name="varRe">Variance of the real part.</param>
    /// <param name="varIm">Variance of the imaginary part.</param>
    /// <param name="covariance">Covariance of the real and imaginary parts.</param>
    /// <returns>Amplitude and phase with their standard deviations.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static PolarValueF32 Polar(float re, float im, float varRe, float varIm, float covariance)
    {
        NativePolarF32 result = default;
        NativeError err = default;
        Native.Check(Native.rm_nufft_polar_f32(new NativeComplexF32(re, im), new NativeComplexVarianceF32(varRe, varIm, covariance), &result, &err), &err);
        return new PolarValueF32(result.Amplitude, result.AmplitudeStdDev, result.Phase, result.PhaseStdDev);
    }
}
