package com.ricemath.nufft;

/** Sign of the exponent. */
public enum Sign {
    /** Exponent with a minus sign. */
    MINUS(0),
    /** Exponent with a plus sign. */
    PLUS(1);

    final int code;

    Sign(int code) {
        this.code = code;
    }
}
