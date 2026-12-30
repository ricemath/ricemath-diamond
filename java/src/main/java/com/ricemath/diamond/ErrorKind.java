package com.ricemath.diamond;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** An argument is not valid; see {@link DiamondException#getField()}. */
    INVALID_INPUT,
    /** The input is valid but the calculation gives no value. */
    NO_VALUE,
    /** A pointer argument was null. */
    NULL_POINTER,
    /** The library caught an internal panic. */
    PANIC,
    /** The error is of no known kind. */
    UNKNOWN_ERROR;

    /**
     * Returns the kind that has the number that the C library uses.
     *
     * @param number the kind number, from 1 to 5
     * @return the kind; {@link #UNKNOWN_ERROR} for any other number
     */
    static ErrorKind ofNumber(int number) {
        return switch (number) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NULL_POINTER;
            case 4 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
