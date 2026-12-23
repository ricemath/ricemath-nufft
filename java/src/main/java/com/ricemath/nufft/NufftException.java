package com.ricemath.nufft;

/** Thrown when the library rejects an input or when the C library cannot be loaded. */
public final class NufftException extends RuntimeException {
    /** Version of the serial form. */
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The argument name. */
    private final String argument;
    /** The rule that failed. */
    private final String reason;
    /** The expected size. */
    private final long expected;
    /** The size found. */
    private final long found;

    /**
     * Makes an exception from the fields of the error detail of the C library.
     *
     * @param kind the error kind
     * @param argument the name of the argument
     * @param reason the rule that failed
     * @param expected the expected size, or 0
     * @param found the size found, or 0
     */
    public NufftException(ErrorKind kind, String argument, String reason, long expected, long found) {
        super(kind + ": " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
    }

    /**
     * Gives the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the name of the argument that failed.
     *
     * @return the argument name
     */
    public String argument() {
        return argument;
    }

    /**
     * Gives the rule that failed.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected size, where the error is about a length.
     *
     * @return the expected size
     */
    public long expected() {
        return expected;
    }

    /**
     * Gives the size found, where the error is about a length.
     *
     * @return the size found
     */
    public long found() {
        return found;
    }
}
