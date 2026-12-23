using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Nufft;

internal static unsafe partial class Native
{
    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, NativeLoader.Resolve);
    }

    internal static void Check(int status, NativeError* err)
    {
        if (status == 0)
        {
            return;
        }

        int kind = err->Kind != 0 ? err->Kind : status;
        ErrorKind k = kind is >= 1 and <= 5 ? (ErrorKind)kind : ErrorKind.Internal;
        string name = Text(err->Name, 32);
        string reason = Text(err->Reason, 64);
        throw new NufftException(k, name, reason, err->Expected, err->Found);
    }

    private static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }

    private static NufftException Bad(ErrorKind kind, string name, string reason, long expected, long found) =>
        new(kind, name, reason, (ulong)Math.Max(expected, 0), (ulong)Math.Max(found, 0));

    internal static long Pairs<T>(ReadOnlySpan<T> v, string name) =>
        v.Length % 2 == 0 ? v.Length / 2 : throw Bad(ErrorKind.Length, name, "a complex array holds pairs", v.Length + 1, v.Length);

    internal static long Rows<T>(ReadOnlySpan<T> v, int dim, string name) =>
        v.Length % dim == 0 ? v.Length / dim : throw Bad(ErrorKind.Length, name, "length is not a multiple of the dimension", dim, v.Length);

    internal static void NonNegative(long v, string name)
    {
        if (v < 0)
        {
            throw Bad(ErrorKind.InvalidInput, name, "must not be negative", 0, v);
        }
    }

    internal static void RequirePositive(long v, string name)
    {
        if (v <= 0)
        {
            throw Bad(ErrorKind.InvalidInput, name, "must be positive", 1, v);
        }
    }

    internal static void RequireDivisible(long total, long count, string name)
    {
        if (total % count != 0)
        {
            throw Bad(ErrorKind.Length, name, "not a whole number of vectors", count, total);
        }
    }

    internal static nuint[] Shape(ReadOnlySpan<long> shape, int dim, string name)
    {
        if (shape.Length != dim)
        {
            throw Bad(ErrorKind.Length, name, "wrong number of axes", dim, shape.Length);
        }

        nuint[] r = new nuint[dim];
        for (int i = 0; i < dim; i++)
        {
            if (shape[i] < 0)
            {
                throw Bad(ErrorKind.InvalidInput, name, "an axis must not be negative", 0, shape[i]);
            }

            r[i] = (nuint)shape[i];
        }

        return r;
    }

    internal static long Product(ReadOnlySpan<long> shape)
    {
        long p = 1;
        foreach (long s in shape)
        {
            try
            {
                p = checked(p * s);
            }
            catch (OverflowException)
            {
                throw Bad(ErrorKind.Overflow, "shape", "the number of modes is too large", long.MaxValue, long.MaxValue);
            }
        }

        return p;
    }
}
