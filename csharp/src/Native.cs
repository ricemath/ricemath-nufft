// Written by csharp/tools/gen_csharp.py from the C header. Do not edit.
using System.Runtime.InteropServices;

namespace RiceMath.Nufft;

internal static unsafe partial class Native
{
    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nudft1_direct(double* points, nuint nPoints, double* strengths, nuint nStrengths, int signFlag, double* @out, nuint nOut, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nudft1_direct_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, int signFlag, double* @out, nuint nOut, double* variance, nuint nVariance, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nudft2_direct(double* points, nuint nPoints, double* modes, nuint nModes, int signFlag, double* @out, nuint nOut, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_scratch_len(nuint n, double eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1(double* points, nuint nPoints, double* strengths, nuint nStrengths, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2(double* points, nuint nPoints, double* modes, nuint nModes, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_u(double* points, nuint nPoints, double* modes, nuint nModes, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nudft1_direct_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, int signFlag, float* @out, nuint nOut, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nudft1_direct_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, int signFlag, float* @out, nuint nOut, float* variance, nuint nVariance, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nudft2_direct_f32(float* points, nuint nPoints, float* modes, nuint nModes, int signFlag, float* @out, nuint nOut, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_scratch_len_f32(nuint n, float eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_f32(float* points, nuint nPoints, float* modes, nuint nModes, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_u_f32(float* points, nuint nPoints, float* modes, nuint nModes, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_grid_scratch_len_2d(nuint* shape, double eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_2d(double* points, nuint nPoints, double* strengths, nuint nStrengths, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_2d(double* points, nuint nPoints, double* modes, nuint nModes, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_2d_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_2d_u(double* points, nuint nPoints, double* modes, nuint nModes, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_grid_scratch_len_2d_f32(nuint* shape, float eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_2d_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_2d_f32(float* points, nuint nPoints, float* modes, nuint nModes, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_2d_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_2d_u_f32(float* points, nuint nPoints, float* modes, nuint nModes, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_grid_scratch_len_3d(nuint* shape, double eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_3d(double* points, nuint nPoints, double* strengths, nuint nStrengths, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_3d(double* points, nuint nPoints, double* modes, nuint nModes, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_3d_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_3d_u(double* points, nuint nPoints, double* modes, nuint nModes, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_grid_scratch_len_3d_f32(nuint* shape, float eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_3d_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_3d_f32(float* points, nuint nPoints, float* modes, nuint nModes, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_3d_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_3d_u_f32(float* points, nuint nPoints, float* modes, nuint nModes, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, nuint* shape, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_scratch_len_1d(double* points, nuint nPoints, double* targets, nuint nTargets, double eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_1d(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* targets, nuint nTargets, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_1d_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, double* targets, nuint nTargets, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_scratch_len_1d_f32(float* points, nuint nPoints, float* targets, nuint nTargets, float eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_1d_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* targets, nuint nTargets, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_1d_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, float* targets, nuint nTargets, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_scratch_len_2d(double* points, nuint nPoints, double* targets, nuint nTargets, double eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_2d(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* targets, nuint nTargets, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_2d_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, double* targets, nuint nTargets, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_scratch_len_2d_f32(float* points, nuint nPoints, float* targets, nuint nTargets, float eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_2d_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* targets, nuint nTargets, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_2d_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, float* targets, nuint nTargets, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_scratch_len_3d(double* points, nuint nPoints, double* targets, nuint nTargets, double eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_3d(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* targets, nuint nTargets, int signFlag, double eps, double* @out, nuint nOut, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_3d_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, double* targets, nuint nTargets, int signFlag, double eps, double* @out, nuint nOut, double* variance, nuint nVariance, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_scratch_len_3d_f32(float* points, nuint nPoints, float* targets, nuint nTargets, float eps, nuint* outLen, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_3d_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* targets, nuint nTargets, int signFlag, float eps, float* @out, nuint nOut, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft3_3d_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, float* targets, nuint nTargets, int signFlag, float eps, float* @out, nuint nOut, float* variance, nuint nVariance, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_batch(double* points, nuint nPoints, double* strengths, nuint nStrengths, nuint count, int signFlag, double eps, int modeOrder, double* @out, nuint nOut, nuint* orderBuf, nuint nOrder, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_batch(double* points, nuint nPoints, double* modes, nuint nModes, nuint count, int signFlag, double eps, int modeOrder, double* @out, nuint nOut, nuint* orderBuf, nuint nOrder, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_batch_u(double* points, nuint nPoints, double* strengths, nuint nStrengths, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, nuint count, int signFlag, double eps, int modeOrder, double* @out, nuint nOut, double* variance, nuint nVariance, nuint* orderBuf, nuint nOrder, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_batch_u(double* points, nuint nPoints, double* modes, nuint nModes, double* stdStrengths, nuint nStdStrengths, double* stdPoints, nuint nStdPoints, nuint count, int signFlag, double eps, int modeOrder, double* @out, nuint nOut, double* variance, nuint nVariance, nuint* orderBuf, nuint nOrder, double* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_batch_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, nuint count, int signFlag, float eps, int modeOrder, float* @out, nuint nOut, nuint* orderBuf, nuint nOrder, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_batch_f32(float* points, nuint nPoints, float* modes, nuint nModes, nuint count, int signFlag, float eps, int modeOrder, float* @out, nuint nOut, nuint* orderBuf, nuint nOrder, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft1_batch_u_f32(float* points, nuint nPoints, float* strengths, nuint nStrengths, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, nuint count, int signFlag, float eps, int modeOrder, float* @out, nuint nOut, float* variance, nuint nVariance, nuint* orderBuf, nuint nOrder, float* scratch, nuint nScratch, NativeError* error);

    [LibraryImport("ricemath_nufft_capi")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_nufft_nufft2_batch_u_f32(float* points, nuint nPoints, float* modes, nuint nModes, float* stdStrengths, nuint nStdStrengths, float* stdPoints, nuint nStdPoints, nuint count, int signFlag, float eps, int modeOrder, float* @out, nuint nOut, float* variance, nuint nVariance, nuint* orderBuf, nuint nOrder, float* scratch, nuint nScratch, NativeError* error);
}
