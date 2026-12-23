package com.ricemath.diamond;

/**
 * A lower and an upper bound of a number, in double precision.
 *
 * @param lower the number cannot be below this value
 * @param upper the number cannot be above this value
 */
public record Bounds(double lower, double upper) {
}
