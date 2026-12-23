package com.ricemath.nufft;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and calls its functions. Holds no state that a call changes. */
final class Native {
    /** The name of the system property that names the library file. */
    static final String PROPERTY = "ricemath.nufft.lib";
    /** The name of the environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_NUFFT_LIB";
    private static final String LIBRARY = "ricemath_nufft_capi";
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP = load();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {
    }

    private static SymbolLookup load() {
        String file = System.mapLibraryName(LIBRARY);
        String named = System.getProperty(PROPERTY);
        if (named == null || named.isEmpty()) {
            named = System.getenv(ENVIRONMENT);
        }
        if (named != null && !named.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
            } catch (IllegalArgumentException e) {
                throw failedLoad(file, e);
            }
        }
        String resource = "/native/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path tmp = Files.createTempFile("ricemath-nufft-", "-" + file);
                tmp.toFile().deleteOnExit();
                Files.copy(in, tmp, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(tmp, Arena.global());
            }
        } catch (IOException | IllegalArgumentException e) {
            throw failedLoad(file, e);
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw failedLoad(file, e);
        }
    }

    private static NufftException failedLoad(String file, Exception cause) {
        NufftException e = new NufftException(ErrorKind.INTERNAL, "library",
            "cannot load " + file + "; set the system property " + PROPERTY + " or the variable "
                + ENVIRONMENT + " to the path of " + file, 0, 0);
        e.initCause(cause);
        return e;
    }

    private static MethodHandle handle(String name) {
        return HANDLES.computeIfAbsent(name, n -> {
            FunctionDescriptor fd = Descriptors.ALL.get(n);
            Optional<MemorySegment> sym = LOOKUP.find(n);
            if (fd == null || sym.isEmpty()) {
                throw new NufftException(ErrorKind.INTERNAL, "library", "missing function " + n, 0, 0);
            }
            return LINKER.downcallHandle(sym.get(), fd);
        });
    }

    /** Calls a C function and returns its status code. */
    static int call(String name, Object... args) {
        try {
            return (int) handle(name).invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    static MemorySegment errorSegment(Arena a) {
        return a.allocate(Layouts.ERROR_SIZE, 8);
    }

    /** Throws the Java exception for a status code that is not OK. */
    static void check(int status, MemorySegment err) {
        if (status == 0) {
            return;
        }
        int kind = err.get(ValueLayout.JAVA_INT, 0);
        throw new NufftException(ErrorKind.fromCode(kind == 0 ? status : kind),
            err.getString(Layouts.ERROR_NAME), err.getString(Layouts.ERROR_REASON),
            err.get(ValueLayout.JAVA_LONG, Layouts.ERROR_EXPECTED),
            err.get(ValueLayout.JAVA_LONG, Layouts.ERROR_FOUND));
    }

    private static NufftException bad(ErrorKind kind, String name, String reason, long expected, long found) {
        return new NufftException(kind, name, reason, expected, found);
    }

    static long pairs(double[] x, String name) {
        return pairsOf(x.length, name);
    }

    static long pairs(float[] x, String name) {
        return pairsOf(x.length, name);
    }

    private static long pairsOf(int length, String name) {
        if (length % 2 != 0) {
            throw bad(ErrorKind.LENGTH, name, "complex values need pairs", length + 1L, length);
        }
        return length / 2L;
    }

    static long rows(double[] x, int width, String name) {
        return rowsOf(x.length, width, name);
    }

    static long rows(float[] x, int width, String name) {
        return rowsOf(x.length, width, name);
    }

    private static long rowsOf(int length, int width, String name) {
        if (length % width != 0) {
            throw bad(ErrorKind.LENGTH, name, "length must be a multiple of " + width, 0, length);
        }
        return length / width;
    }

    static void requireLength(long[] shape, int dim, String name) {
        if (shape.length != dim) {
            throw bad(ErrorKind.LENGTH, name, "needs " + dim + " values", dim, shape.length);
        }
    }

    static long product(long[] shape) {
        long p = 1;
        for (long s : shape) {
            if (s < 0) {
                throw bad(ErrorKind.INVALID_INPUT, "shape", "must not be negative", 0, 0);
            }
            try {
                p = Math.multiplyExact(p, s);
            } catch (ArithmeticException e) {
                throw bad(ErrorKind.OVERFLOW, "shape", "size is too large", 0, 0);
            }
        }
        return p;
    }

    static void requirePositive(long v, String name) {
        if (v <= 0) {
            throw bad(ErrorKind.INVALID_INPUT, name, "must be at least 1", 1, v);
        }
    }

    static void requireDivisible(long total, long count, String name) {
        if (total % count != 0) {
            throw bad(ErrorKind.LENGTH, name, "length does not fit count", 0, total);
        }
    }

    static long bytes(long n, long each) {
        try {
            return Math.multiplyExact(n, each);
        } catch (ArithmeticException e) {
            throw bad(ErrorKind.OVERFLOW, "size", "size is too large", 0, 0);
        }
    }

    static long scratchLen(Arena a, String name, MemorySegment shape, Object eps) {
        MemorySegment out = a.allocate(8, 8);
        MemorySegment err = errorSegment(a);
        check(call(name, shape, eps, out, err), err);
        return out.get(ValueLayout.JAVA_LONG, 0);
    }

    static long scratchLen1(Arena a, String name, long n, Object eps) {
        MemorySegment out = a.allocate(8, 8);
        MemorySegment err = errorSegment(a);
        check(call(name, n, eps, out, err), err);
        return out.get(ValueLayout.JAVA_LONG, 0);
    }

    static long scratchLen3(Arena a, String name, MemorySegment points, long nPoints,
            MemorySegment targets, long nTargets, Object eps) {
        MemorySegment out = a.allocate(8, 8);
        MemorySegment err = errorSegment(a);
        check(call(name, points, nPoints, targets, nTargets, eps, out, err), err);
        return out.get(ValueLayout.JAVA_LONG, 0);
    }
}
