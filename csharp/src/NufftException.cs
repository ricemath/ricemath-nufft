namespace RiceMath.Nufft;

/// <summary>The C library, or a check before the call, rejected an input.</summary>
public sealed class NufftException : Exception
{
    /// <summary>Creates the exception.</summary>
    /// <param name="kind">Kind of the error.</param>
    /// <param name="argument">Name of the argument.</param>
    /// <param name="reason">Short reason.</param>
    /// <param name="expected">Expected size, when the error is about a length.</param>
    /// <param name="found">Size found, when the error is about a length.</param>
    public NufftException(ErrorKind kind, string argument, string reason, ulong expected, ulong found)
        : base($"{kind}: {argument}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
        Expected = expected;
        Found = found;
    }

    /// <summary>Kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Name of the argument.</summary>
    public string Argument { get; }

    /// <summary>Short reason.</summary>
    public string Reason { get; }

    /// <summary>Expected size, when the error is about a length.</summary>
    public ulong Expected { get; }

    /// <summary>Size found, when the error is about a length.</summary>
    public ulong Found { get; }
}
