using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Nufft;

/// <summary>Finds and loads the C library <c>ricemath_nufft_capi</c>.</summary>
public static class NativeLoader
{
    /// <summary>Name of the environment variable that holds the path of the library file.</summary>
    public const string VariableName = "RICEMATH_NUFFT_LIB";

    internal const string LibraryName = "ricemath_nufft_capi";

    /// <summary>File name of the library on this system.</summary>
    public static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_nufft_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_nufft_capi.dylib"
        : "libricemath_nufft_capi.so";

    /// <summary>Runtime identifier folder of the package library, such as linux-x64.</summary>
    public static string RuntimeFolder
    {
        get
        {
            string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
            string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
            return $"{os}-{arch}";
        }
    }

    /// <summary>Tries the places in order: the file of the variable, the package library, the system search.</summary>
    /// <param name="variableValue">Value of the variable, or null.</param>
    /// <param name="packageDirectory">Folder that holds <c>runtimes/&lt;rid&gt;/native</c>, or null.</param>
    /// <param name="systemSearch">Whether to use the system search at the end.</param>
    /// <param name="handle">The library handle on success.</param>
    /// <param name="message">On failure, a message that names the variable and the file name.</param>
    /// <returns>True when the library loaded.</returns>
    public static bool TryLoad(string? variableValue, string? packageDirectory, bool systemSearch, out IntPtr handle, out string message)
    {
        handle = IntPtr.Zero;
        message = string.Empty;
        if (!string.IsNullOrEmpty(variableValue) && NativeLibrary.TryLoad(variableValue, out handle))
        {
            return true;
        }

        if (packageDirectory is not null)
        {
            string packaged = Path.Combine(packageDirectory, "runtimes", RuntimeFolder, "native", FileName);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle))
            {
                return true;
            }

            string beside = Path.Combine(packageDirectory, FileName);
            if (File.Exists(beside) && NativeLibrary.TryLoad(beside, out handle))
            {
                return true;
            }
        }

        if (systemSearch && NativeLibrary.TryLoad(FileName, out handle))
        {
            return true;
        }

        string given = string.IsNullOrEmpty(variableValue) ? "is not set" : $"is set to '{variableValue}', which did not load";
        message = $"The C library of RiceMath.Nufft was not found. The expected file is {FileName}. "
            + $"Set the environment variable {VariableName} to the full path of that file. The variable {given}.";
        return false;
    }

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        if (TryLoad(Environment.GetEnvironmentVariable(VariableName), AppContext.BaseDirectory, false, out IntPtr h, out _))
        {
            return h;
        }

        if (NativeLibrary.TryLoad(name, assembly, searchPath, out h) || NativeLibrary.TryLoad(FileName, out h))
        {
            return h;
        }

        _ = TryLoad(Environment.GetEnvironmentVariable(VariableName), AppContext.BaseDirectory, false, out _, out string message);
        throw new DllNotFoundException(message);
    }
}
