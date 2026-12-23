package com.ricemath.nufft;

/** Order of the modes in a batch result. */
public enum ModeOrder {
    /** Modes rise from the most negative mode. */
    RISING(0),
    /** Mode 0 first, the negative modes last, as an FFT gives them. */
    FFT(1);

    final int code;

    ModeOrder(int code) {
        this.code = code;
    }
}
