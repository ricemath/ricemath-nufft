package com.ricemath.nufft;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** A value is out of range or not finite. */
    INVALID_INPUT,
    /** A length is wrong. */
    LENGTH,
    /** A size is too large for the library. */
    OVERFLOW,
    /** A required array is missing. */
    NULL_POINTER,
    /** A fault inside the library. */
    INTERNAL;

    static ErrorKind fromCode(int code) {
        return switch (code) {
            case 1 -> INVALID_INPUT;
            case 2 -> LENGTH;
            case 3 -> OVERFLOW;
            case 4 -> NULL_POINTER;
            default -> INTERNAL;
        };
    }
}
