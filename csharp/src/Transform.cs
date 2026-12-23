// Written by csharp/tools/gen_csharp.py from the C header. Do not edit.
namespace RiceMath.Nufft;

/// <summary>
/// Non-uniform fast Fourier transforms. Each method calls one function of the C library.
/// Each call uses its own buffers, so the methods are safe to call from many threads.
/// </summary>
public static unsafe partial class Transform
{
    /// <summary>
    /// Calls rm_nufft_nudft1_direct. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nudft1Direct(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, long nModes, Sign sign)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        Native.NonNegative(nModes, "nModes");
        double[] result = new double[checked(2 * nModes)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, pResult = result)
        {
            Native.Check(Native.rm_nufft_nudft1_direct(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, (int)sign, pResult, (nuint)(nModes), &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nudft1_direct_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nudft1DirectU(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, long nModes, Sign sign)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.NonNegative(nModes, "nModes");
        double[] result = new double[checked(2 * nModes)];
        double[] variances = new double[checked(3 * nModes)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances)
        {
            Native.Check(Native.rm_nufft_nudft1_direct_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (int)sign, pResult, (nuint)(nModes), pVariances, (nuint)(nModes), &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nudft2_direct. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="sign">sign of the exponent</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nudft2Direct(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, Sign sign)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        double[] result = new double[checked(2 * nPoints)];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, pResult = result)
        {
            Native.Check(Native.rm_nufft_nudft2_direct(sPoints, (nuint)nPoints, sModes, (nuint)nModes, (int)sign, pResult, (nuint)(nPoints), &err), &err);
        }
        return result;
    }

    /// <summary>Number of complex scratch cells that a transform with n modes needs. Calls rm_nufft_scratch_len.</summary>
    /// <param name="n">number of modes</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long ScratchLen(long n, double eps)
    {
        Native.NonNegative(n, "n");
        nuint result = 0;
        NativeError err = default;
        Native.Check(Native.rm_nufft_scratch_len((nuint)n, eps, &result, &err), &err);
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft1(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, long nModes, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        Native.NonNegative(nModes, "nModes");
        double[] result = new double[checked(2 * nModes)];
        long nScratch = ScratchLen(nModes, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft1(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, (int)sign, eps, pResult, (nuint)(nModes), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft2(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        double[] result = new double[checked(2 * nPoints)];
        long nScratch = ScratchLen(nModes, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft2(sPoints, (nuint)nPoints, sModes, (nuint)nModes, (int)sign, eps, pResult, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft1U(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, long nModes, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.NonNegative(nModes, "nModes");
        double[] result = new double[checked(2 * nModes)];
        double[] variances = new double[checked(3 * nModes)];
        long nScratch = ScratchLen(checked(2 * nModes + 1), eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft1_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (int)sign, eps, pResult, (nuint)(nModes), pVariances, (nuint)(nModes), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft2U(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        double[] result = new double[checked(2 * nPoints)];
        double[] variances = new double[checked(3 * nPoints)];
        long nScratch = ScratchLen(checked(2 * nModes + 1), eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft2_u(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (int)sign, eps, pResult, (nuint)(nPoints), pVariances, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nudft1_direct_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nudft1Direct(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, long nModes, Sign sign)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        Native.NonNegative(nModes, "nModes");
        float[] result = new float[checked(2 * nModes)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, pResult = result)
        {
            Native.Check(Native.rm_nufft_nudft1_direct_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, (int)sign, pResult, (nuint)(nModes), &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nudft1_direct_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nudft1DirectU(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, long nModes, Sign sign)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.NonNegative(nModes, "nModes");
        float[] result = new float[checked(2 * nModes)];
        float[] variances = new float[checked(3 * nModes)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances)
        {
            Native.Check(Native.rm_nufft_nudft1_direct_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (int)sign, pResult, (nuint)(nModes), pVariances, (nuint)(nModes), &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nudft2_direct_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="sign">sign of the exponent</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nudft2Direct(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, Sign sign)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        float[] result = new float[checked(2 * nPoints)];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, pResult = result)
        {
            Native.Check(Native.rm_nufft_nudft2_direct_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, (int)sign, pResult, (nuint)(nPoints), &err), &err);
        }
        return result;
    }

    /// <summary>Number of complex scratch cells that a transform with n modes needs. Calls rm_nufft_scratch_len_f32.</summary>
    /// <param name="n">number of modes</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long ScratchLen(long n, float eps)
    {
        Native.NonNegative(n, "n");
        nuint result = 0;
        NativeError err = default;
        Native.Check(Native.rm_nufft_scratch_len_f32((nuint)n, eps, &result, &err), &err);
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft1(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, long nModes, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        Native.NonNegative(nModes, "nModes");
        float[] result = new float[checked(2 * nModes)];
        long nScratch = ScratchLen(nModes, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft1_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, (int)sign, eps, pResult, (nuint)(nModes), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft2(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        float[] result = new float[checked(2 * nPoints)];
        long nScratch = ScratchLen(nModes, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft2_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, (int)sign, eps, pResult, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft1U(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, long nModes, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.NonNegative(nModes, "nModes");
        float[] result = new float[checked(2 * nModes)];
        float[] variances = new float[checked(3 * nModes)];
        long nScratch = ScratchLen(checked(2 * nModes + 1), eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft1_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (int)sign, eps, pResult, (nuint)(nModes), pVariances, (nuint)(nModes), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft2U(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        float[] result = new float[checked(2 * nPoints)];
        float[] variances = new float[checked(3 * nPoints)];
        long nScratch = ScratchLen(checked(2 * nModes + 1), eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft2_u_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (int)sign, eps, pResult, (nuint)(nPoints), pVariances, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_2d.</summary>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long GridScratchLen2D(ReadOnlySpan<long> shape, double eps)
    {
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        nuint result = 0;
        NativeError err = default;
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_grid_scratch_len_2d(pShape, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_2d. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft12D(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * cells)];
        long nScratch = GridScratchLen2D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_2d(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, pShape, (int)sign, eps, pResult, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_2d. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft22D(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nModes = Native.Pairs(modes, "modes");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * nPoints)];
        long nScratch = GridScratchLen2D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_2d(sPoints, (nuint)nPoints, sModes, (nuint)nModes, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_2d_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft12DU(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 2, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * cells)];
        double[] variances = new double[checked(3 * cells)];
        long nScratch = GridScratchLen2D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_2d_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(cells), pVariances, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_2d_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft22DU(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 2, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * nPoints)];
        double[] variances = new double[checked(3 * nPoints)];
        long nScratch = GridScratchLen2D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_2d_u(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pVariances, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_2d_f32.</summary>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long GridScratchLen2D(ReadOnlySpan<long> shape, float eps)
    {
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        nuint result = 0;
        NativeError err = default;
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_grid_scratch_len_2d_f32(pShape, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_2d_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft12D(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * cells)];
        long nScratch = GridScratchLen2D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_2d_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, pShape, (int)sign, eps, pResult, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_2d_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft22D(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nModes = Native.Pairs(modes, "modes");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * nPoints)];
        long nScratch = GridScratchLen2D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_2d_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_2d_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft12DU(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 2, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * cells)];
        float[] variances = new float[checked(3 * cells)];
        long nScratch = GridScratchLen2D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_2d_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(cells), pVariances, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_2d_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft22DU(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 2, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 2, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * nPoints)];
        float[] variances = new float[checked(3 * nPoints)];
        long nScratch = GridScratchLen2D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_2d_u_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pVariances, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_3d.</summary>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long GridScratchLen3D(ReadOnlySpan<long> shape, double eps)
    {
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        nuint result = 0;
        NativeError err = default;
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_grid_scratch_len_3d(pShape, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_3d. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft13D(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * cells)];
        long nScratch = GridScratchLen3D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_3d(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, pShape, (int)sign, eps, pResult, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_3d. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft23D(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nModes = Native.Pairs(modes, "modes");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * nPoints)];
        long nScratch = GridScratchLen3D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_3d(sPoints, (nuint)nPoints, sModes, (nuint)nModes, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_3d_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft13DU(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 3, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * cells)];
        double[] variances = new double[checked(3 * cells)];
        long nScratch = GridScratchLen3D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_3d_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(cells), pVariances, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_3d_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft23DU(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, ReadOnlySpan<long> shape, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 3, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        double[] result = new double[checked(2 * nPoints)];
        double[] variances = new double[checked(3 * nPoints)];
        long nScratch = GridScratchLen3D(shape, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_3d_u(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pVariances, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>Number of complex scratch cells for a grid transform of this shape. Calls rm_nufft_grid_scratch_len_3d_f32.</summary>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long GridScratchLen3D(ReadOnlySpan<long> shape, float eps)
    {
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        nuint result = 0;
        NativeError err = default;
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_grid_scratch_len_3d_f32(pShape, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_3d_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft13D(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * cells)];
        long nScratch = GridScratchLen3D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_3d_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, pShape, (int)sign, eps, pResult, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_3d_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft23D(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nModes = Native.Pairs(modes, "modes");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * nPoints)];
        long nScratch = GridScratchLen3D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_3d_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_3d_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft13DU(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 3, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * cells)];
        float[] variances = new float[checked(3 * cells)];
        long nScratch = GridScratchLen3D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft1_3d_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(cells), pVariances, (nuint)(cells), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_3d_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="shape">number of modes on each axis</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft23DU(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, ReadOnlySpan<long> shape, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 3, "std_points");
        nuint[] shapeArray = Native.Shape(shape, 3, "shape");
        long cells = Native.Product(shape);
        float[] result = new float[checked(2 * nPoints)];
        float[] variances = new float[checked(3 * nPoints)];
        long nScratch = GridScratchLen3D(shape, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pShape = shapeArray)
        {
            Native.Check(Native.rm_nufft_nufft2_3d_u_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, pShape, (int)sign, eps, pResult, (nuint)(nPoints), pVariances, (nuint)(nPoints), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_1d.</summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long Nufft3ScratchLen1D(ReadOnlySpan<double> points, ReadOnlySpan<double> targets, double eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nTargets = Native.Rows(targets, 1, "targets");
        nuint result = 0;
        NativeError err = default;
        fixed (double* sPoints = points, sTargets = targets)
        {
            Native.Check(Native.rm_nufft_nufft3_scratch_len_1d(sPoints, (nuint)nPoints, sTargets, (nuint)nTargets, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_1d. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft31D(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> targets, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nTargets = Native.Rows(targets, 1, "targets");
        double[] result = new double[checked(2 * nTargets)];
        long nScratch = Nufft3ScratchLen1D(points, targets, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sTargets = targets, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_1d(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_1d_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft31DU(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, ReadOnlySpan<double> targets, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        long nTargets = Native.Rows(targets, 1, "targets");
        double[] result = new double[checked(2 * nTargets)];
        double[] variances = new double[checked(3 * nTargets)];
        long nScratch = Nufft3ScratchLen1D(points, targets, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, sTargets = targets, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_1d_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pVariances, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_1d_f32.</summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long Nufft3ScratchLen1D(ReadOnlySpan<float> points, ReadOnlySpan<float> targets, float eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nTargets = Native.Rows(targets, 1, "targets");
        nuint result = 0;
        NativeError err = default;
        fixed (float* sPoints = points, sTargets = targets)
        {
            Native.Check(Native.rm_nufft_nufft3_scratch_len_1d_f32(sPoints, (nuint)nPoints, sTargets, (nuint)nTargets, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_1d_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft31D(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> targets, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nTargets = Native.Rows(targets, 1, "targets");
        float[] result = new float[checked(2 * nTargets)];
        long nScratch = Nufft3ScratchLen1D(points, targets, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sTargets = targets, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_1d_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_1d_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft31DU(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, ReadOnlySpan<float> targets, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        long nTargets = Native.Rows(targets, 1, "targets");
        float[] result = new float[checked(2 * nTargets)];
        float[] variances = new float[checked(3 * nTargets)];
        long nScratch = Nufft3ScratchLen1D(points, targets, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, sTargets = targets, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_1d_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pVariances, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_2d.</summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long Nufft3ScratchLen2D(ReadOnlySpan<double> points, ReadOnlySpan<double> targets, double eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nTargets = Native.Rows(targets, 2, "targets");
        nuint result = 0;
        NativeError err = default;
        fixed (double* sPoints = points, sTargets = targets)
        {
            Native.Check(Native.rm_nufft_nufft3_scratch_len_2d(sPoints, (nuint)nPoints, sTargets, (nuint)nTargets, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_2d. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft32D(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> targets, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nTargets = Native.Rows(targets, 2, "targets");
        double[] result = new double[checked(2 * nTargets)];
        long nScratch = Nufft3ScratchLen2D(points, targets, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sTargets = targets, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_2d(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_2d_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft32DU(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, ReadOnlySpan<double> targets, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 2, "std_points");
        long nTargets = Native.Rows(targets, 2, "targets");
        double[] result = new double[checked(2 * nTargets)];
        double[] variances = new double[checked(3 * nTargets)];
        long nScratch = Nufft3ScratchLen2D(points, targets, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, sTargets = targets, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_2d_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pVariances, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_2d_f32.</summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long Nufft3ScratchLen2D(ReadOnlySpan<float> points, ReadOnlySpan<float> targets, float eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nTargets = Native.Rows(targets, 2, "targets");
        nuint result = 0;
        NativeError err = default;
        fixed (float* sPoints = points, sTargets = targets)
        {
            Native.Check(Native.rm_nufft_nufft3_scratch_len_2d_f32(sPoints, (nuint)nPoints, sTargets, (nuint)nTargets, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_2d_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft32D(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> targets, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nTargets = Native.Rows(targets, 2, "targets");
        float[] result = new float[checked(2 * nTargets)];
        long nScratch = Nufft3ScratchLen2D(points, targets, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sTargets = targets, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_2d_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_2d_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 2 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft32DU(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, ReadOnlySpan<float> targets, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 2, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 2, "std_points");
        long nTargets = Native.Rows(targets, 2, "targets");
        float[] result = new float[checked(2 * nTargets)];
        float[] variances = new float[checked(3 * nTargets)];
        long nScratch = Nufft3ScratchLen2D(points, targets, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, sTargets = targets, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_2d_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pVariances, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_3d.</summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long Nufft3ScratchLen3D(ReadOnlySpan<double> points, ReadOnlySpan<double> targets, double eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nTargets = Native.Rows(targets, 3, "targets");
        nuint result = 0;
        NativeError err = default;
        fixed (double* sPoints = points, sTargets = targets)
        {
            Native.Check(Native.rm_nufft_nufft3_scratch_len_3d(sPoints, (nuint)nPoints, sTargets, (nuint)nTargets, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_3d. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft33D(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> targets, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nTargets = Native.Rows(targets, 3, "targets");
        double[] result = new double[checked(2 * nTargets)];
        long nScratch = Nufft3ScratchLen3D(points, targets, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sTargets = targets, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_3d(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_3d_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft33DU(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, ReadOnlySpan<double> targets, Sign sign, double eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 3, "std_points");
        long nTargets = Native.Rows(targets, 3, "targets");
        double[] result = new double[checked(2 * nTargets)];
        double[] variances = new double[checked(3 * nTargets)];
        long nScratch = Nufft3ScratchLen3D(points, targets, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, sTargets = targets, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_3d_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pVariances, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>Number of complex scratch cells for a type 3 transform. Calls rm_nufft_nufft3_scratch_len_3d_f32.</summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long Nufft3ScratchLen3D(ReadOnlySpan<float> points, ReadOnlySpan<float> targets, float eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nTargets = Native.Rows(targets, 3, "targets");
        nuint result = 0;
        NativeError err = default;
        fixed (float* sPoints = points, sTargets = targets)
        {
            Native.Check(Native.rm_nufft_nufft3_scratch_len_3d_f32(sPoints, (nuint)nPoints, sTargets, (nuint)nTargets, eps, &result, &err), &err);
        }
        return checked((long)result);
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_3d_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft33D(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> targets, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nTargets = Native.Rows(targets, 3, "targets");
        float[] result = new float[checked(2 * nTargets)];
        long nScratch = Nufft3ScratchLen3D(points, targets, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sTargets = targets, pResult = result, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_3d_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft3_3d_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 3 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="targets">target frequency rows</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft33DU(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, ReadOnlySpan<float> targets, Sign sign, float eps)
    {
        long nPoints = Native.Rows(points, 3, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 3, "std_points");
        long nTargets = Native.Rows(targets, 3, "targets");
        float[] result = new float[checked(2 * nTargets)];
        float[] variances = new float[checked(3 * nTargets)];
        long nScratch = Nufft3ScratchLen3D(points, targets, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, sTargets = targets, pResult = result, pVariances = variances, pScratch = scratch)
        {
            Native.Check(Native.rm_nufft_nufft3_3d_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, sTargets, (nuint)nTargets, (int)sign, eps, pResult, (nuint)(nTargets), pVariances, (nuint)(nTargets), pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_batch. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft1Batch(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, long nModes, long count, Sign sign, double eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        Native.NonNegative(nModes, "nModes");
        Native.RequirePositive(count, "count");
        double[] result = new double[checked(2 * checked(nModes * count))];
        long nScratch = ScratchLen(nModes, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft1_batch(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nModes * count)), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_batch. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static double[] Nufft2Batch(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, long count, Sign sign, double eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        Native.RequirePositive(count, "count");
        Native.RequireDivisible(nModes, count, "modes");
        long modesPerVector = nModes / count;
        double[] result = new double[checked(2 * checked(nPoints * count))];
        long nScratch = ScratchLen(modesPerVector, eps);
        double[] scratch = new double[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft2_batch(sPoints, (nuint)nPoints, sModes, (nuint)nModes, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nPoints * count)), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_batch_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft1BatchU(ReadOnlySpan<double> points, ReadOnlySpan<double> strengths, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, long nModes, long count, Sign sign, double eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.NonNegative(nModes, "nModes");
        Native.RequirePositive(count, "count");
        double[] result = new double[checked(2 * checked(nModes * count))];
        double[] variances = new double[checked(3 * nModes)];
        long nScratch = ScratchLen(checked(2 * nModes + 1), eps);
        double[] scratch = new double[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (double* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft1_batch_u(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nModes * count)), pVariances, (nuint)(nModes), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_batch_u. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVariance Nufft2BatchU(ReadOnlySpan<double> points, ReadOnlySpan<double> modes, ReadOnlySpan<double> stdStrengths, ReadOnlySpan<double> stdPoints, long count, Sign sign, double eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.RequirePositive(count, "count");
        Native.RequireDivisible(nModes, count, "modes");
        long modesPerVector = nModes / count;
        double[] result = new double[checked(2 * checked(nPoints * count))];
        double[] variances = new double[checked(3 * nPoints)];
        long nScratch = ScratchLen(checked(2 * modesPerVector + 1), eps);
        double[] scratch = new double[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (double* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft2_batch_u(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nPoints * count)), pVariances, (nuint)(nPoints), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVariance(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_batch_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft1Batch(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, long nModes, long count, Sign sign, float eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        Native.NonNegative(nModes, "nModes");
        Native.RequirePositive(count, "count");
        float[] result = new float[checked(2 * checked(nModes * count))];
        long nScratch = ScratchLen(nModes, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, pResult = result, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft1_batch_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nModes * count)), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_batch_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static float[] Nufft2Batch(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, long count, Sign sign, float eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        Native.RequirePositive(count, "count");
        Native.RequireDivisible(nModes, count, "modes");
        long modesPerVector = nModes / count;
        float[] result = new float[checked(2 * checked(nPoints * count))];
        long nScratch = ScratchLen(modesPerVector, eps);
        float[] scratch = new float[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, pResult = result, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft2_batch_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nPoints * count)), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return result;
    }

    /// <summary>
    /// Calls rm_nufft_nufft1_batch_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="strengths">complex strengths, one pair per point</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="nModes">number of modes</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft1BatchU(ReadOnlySpan<float> points, ReadOnlySpan<float> strengths, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, long nModes, long count, Sign sign, float eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nStrengths = Native.Pairs(strengths, "strengths");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.NonNegative(nModes, "nModes");
        Native.RequirePositive(count, "count");
        float[] result = new float[checked(2 * checked(nModes * count))];
        float[] variances = new float[checked(3 * nModes)];
        long nScratch = ScratchLen(checked(2 * nModes + 1), eps);
        float[] scratch = new float[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (float* sPoints = points, sStrengths = strengths, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft1_batch_u_f32(sPoints, (nuint)nPoints, sStrengths, (nuint)nStrengths, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nModes * count)), pVariances, (nuint)(nModes), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }

    /// <summary>
    /// Calls rm_nufft_nufft2_batch_u_f32. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of 1 value(s).
    /// </summary>
    /// <param name="points">point rows, in radians</param>
    /// <param name="modes">complex modes, one pair per mode</param>
    /// <param name="stdStrengths">standard deviations of the complex values, as pairs</param>
    /// <param name="stdPoints">standard deviations of the point coordinates</param>
    /// <param name="count">number of vectors</param>
    /// <param name="sign">sign of the exponent</param>
    /// <param name="eps">tolerance</param>
    /// <param name="modeOrder">order of the modes</param>
    /// <returns>The result and its variances.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static WithVarianceF32 Nufft2BatchU(ReadOnlySpan<float> points, ReadOnlySpan<float> modes, ReadOnlySpan<float> stdStrengths, ReadOnlySpan<float> stdPoints, long count, Sign sign, float eps, ModeOrder modeOrder)
    {
        long nPoints = Native.Rows(points, 1, "points");
        long nModes = Native.Pairs(modes, "modes");
        long nStdStrengths = Native.Pairs(stdStrengths, "std_strengths");
        long nStdPoints = Native.Rows(stdPoints, 1, "std_points");
        Native.RequirePositive(count, "count");
        Native.RequireDivisible(nModes, count, "modes");
        long modesPerVector = nModes / count;
        float[] result = new float[checked(2 * checked(nPoints * count))];
        float[] variances = new float[checked(3 * nPoints)];
        long nScratch = ScratchLen(checked(2 * modesPerVector + 1), eps);
        float[] scratch = new float[checked(2 * nScratch)];
        nuint[] orderBuf = new nuint[nPoints];
        NativeError err = default;
        fixed (float* sPoints = points, sModes = modes, sStdStrengths = stdStrengths, sStdPoints = stdPoints, pResult = result, pVariances = variances, pScratch = scratch)
        fixed (nuint* pOrder = orderBuf)
        {
            Native.Check(Native.rm_nufft_nufft2_batch_u_f32(sPoints, (nuint)nPoints, sModes, (nuint)nModes, sStdStrengths, (nuint)nStdStrengths, sStdPoints, (nuint)nStdPoints, (nuint)count, (int)sign, eps, (int)modeOrder, pResult, (nuint)(checked(nPoints * count)), pVariances, (nuint)(nPoints), pOrder, (nuint)nPoints, pScratch, (nuint)nScratch, &err), &err);
        }
        return new WithVarianceF32(result, variances);
    }
}
