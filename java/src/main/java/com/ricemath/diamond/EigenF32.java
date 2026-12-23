package com.ricemath.diamond;

/**
 * The eigenvalues and eigenvectors of a Hermitian matrix, in single precision.
 *
 * @param values the eigenvalues, from the smallest to the largest
 * @param vectors the eigenvectors as a row-major complex matrix, pairs re, im
 */
public record EigenF32(float[] values, float[] vectors) {
}
