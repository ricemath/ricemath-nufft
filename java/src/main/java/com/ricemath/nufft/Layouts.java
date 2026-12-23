package com.ricemath.nufft;

import java.lang.foreign.AddressLayout;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.ValueLayout;

/** Memory layouts of the C types of the library. */
final class Layouts {
    static final ValueLayout INT = ValueLayout.JAVA_INT;
    static final ValueLayout LONG = ValueLayout.JAVA_LONG;
    static final ValueLayout DOUBLE = ValueLayout.JAVA_DOUBLE;
    static final ValueLayout FLOAT = ValueLayout.JAVA_FLOAT;
    static final AddressLayout ADDR = ValueLayout.ADDRESS;
    /** rm_nufft_complex. */
    static final MemoryLayout CPLX = MemoryLayout.structLayout(DOUBLE, DOUBLE);
    /** rm_nufft_complex_variance. */
    static final MemoryLayout CVAR = MemoryLayout.structLayout(DOUBLE, DOUBLE, DOUBLE);
    /** rm_nufft_complex_f32. */
    static final MemoryLayout CPLX32 = MemoryLayout.structLayout(FLOAT, FLOAT);
    /** rm_nufft_complex_variance_f32. */
    static final MemoryLayout CVAR32 = MemoryLayout.structLayout(FLOAT, FLOAT, FLOAT);
    /** Size in bytes of rm_nufft_error. */
    static final long ERROR_SIZE = 120;
    /** Offset of the name field of rm_nufft_error. */
    static final long ERROR_NAME = 4;
    /** Offset of the reason field of rm_nufft_error. */
    static final long ERROR_REASON = 36;
    /** Offset of the expected field of rm_nufft_error. */
    static final long ERROR_EXPECTED = 104;
    /** Offset of the found field of rm_nufft_error. */
    static final long ERROR_FOUND = 112;

    private Layouts() {
    }
}
