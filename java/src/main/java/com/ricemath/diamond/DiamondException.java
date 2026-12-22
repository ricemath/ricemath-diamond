package com.ricemath.diamond;

import java.util.OptionalDouble;
import java.util.OptionalInt;
import java.util.OptionalLong;

/** The error of a call that the C library rejects. It holds the kind and the fields of the C error detail. */
public final class DiamondException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The name of the field in error. */
    private final String field;
    /** The reason text. */
    private final String reason;
    /** The index of the parameter in error. */
    private final int parameter;
    /** The counts of the C error detail. */
    private final long[] counts;
    /** The values of the C error detail. */
    private final double[] values;

    /**
     * Makes an error.
     *
     * @param kind the kind of the error
     * @param field the name of the argument, or an empty text
     * @param reason the reason in plain words
     * @param parameter the zero-based position of the C parameter, or -1
     * @param counts expected, found and index; -1 for a missing item
     * @param values expected value and found value; NaN for a missing item
     */
    DiamondException(ErrorKind kind, String field, String reason, int parameter, long[] counts, double[] values) {
        super(kind + (field.isEmpty() ? "" : " " + field) + ": " + reason);
        this.kind = kind;
        this.field = field;
        this.reason = reason;
        this.parameter = parameter;
        this.counts = counts.clone();
        this.values = values.clone();
    }

    /**
     * Makes an invalid-input error that the binding finds before the call.
     *
     * @param field the name of the argument
     * @param reason the reason in plain words
     * @return the error
     */
    static DiamondException invalid(String field, String reason) {
        return new DiamondException(ErrorKind.INVALID_INPUT, field, reason, -1, new long[] {-1, -1, -1},
                new double[] {Double.NaN, Double.NaN});
    }

    /**
     * Returns the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind getKind() {
        return kind;
    }

    /**
     * Returns the name of the argument that the library names.
     *
     * @return the name, or an empty text
     */
    public String getField() {
        return field;
    }

    /**
     * Returns the reason in plain words.
     *
     * @return the reason
     */
    public String getReason() {
        return reason;
    }

    /**
     * Returns the zero-based position of the C parameter that the error names.
     *
     * @return the position, or empty when no parameter matches
     */
    public OptionalInt getParameter() {
        return parameter < 0 ? OptionalInt.empty() : OptionalInt.of(parameter);
    }

    /**
     * Returns the expected count of the error detail.
     *
     * @return the count, or empty when the library gave none
     */
    public OptionalLong getExpected() {
        return counts[0] < 0 ? OptionalLong.empty() : OptionalLong.of(counts[0]);
    }

    /**
     * Returns the found count of the error detail.
     *
     * @return the count, or empty when the library gave none
     */
    public OptionalLong getFound() {
        return counts[1] < 0 ? OptionalLong.empty() : OptionalLong.of(counts[1]);
    }

    /**
     * Returns the index of the error detail.
     *
     * @return the index, or empty when the library gave none
     */
    public OptionalLong getIndex() {
        return counts[2] < 0 ? OptionalLong.empty() : OptionalLong.of(counts[2]);
    }

    /**
     * Returns the expected number of the error detail.
     *
     * @return the number, or empty when the library gave none
     */
    public OptionalDouble getExpectedValue() {
        return Double.isNaN(values[0]) ? OptionalDouble.empty() : OptionalDouble.of(values[0]);
    }

    /**
     * Returns the found number of the error detail.
     *
     * @return the number, or empty when the library gave none
     */
    public OptionalDouble getFoundValue() {
        return Double.isNaN(values[1]) ? OptionalDouble.empty() : OptionalDouble.of(values[1]);
    }
}
