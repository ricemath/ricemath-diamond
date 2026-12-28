package com.ricemath.diamond.kotlin

import com.ricemath.diamond.Diamond as JavaDiamond

/** The exception that a call throws when the C library rejects the input. It has `kind`, `field` and `reason`. */
typealias DiamondException = com.ricemath.diamond.DiamondException

/** The kind of an error: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. */
typealias ErrorKind = com.ricemath.diamond.ErrorKind

/**
 * A lower and an upper bound of a number.
 *
 * @property lower the number cannot be below this value
 * @property upper the number cannot be above this value
 */
data class Bounds<T>(val lower: T, val upper: T)

/**
 * The eigenvalues and eigenvectors of a Hermitian matrix.
 *
 * @property values the eigenvalues, from the smallest to the largest
 * @property vectors the eigenvectors as a row-major complex matrix, pairs re, im
 */
data class Eigen<T>(val values: T, val vectors: T)

/** Diamond-norm calls of the C library. Each call forwards to the Java class of the same name. */
object Diamond {
    /**
     * Gives the version of the C library.
     *
     * @return the version text
     */
    fun version(): String = JavaDiamond.version()

    /**
     * Calls the C function rm_diamond_pauli_diagonal_diamond.
     *
     * @param n the size argument n of the C function; not negative
     * @param c the real numbers c
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliDiagonalDiamond(n: Int, c: DoubleArray): Double =
        JavaDiamond.pauliDiagonalDiamond(n, c)

    /**
     * Calls the C function rm_diamond_pauli_diagonal_diamond_f32.
     *
     * @param n the size argument n of the C function; not negative
     * @param c the real numbers c
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliDiagonalDiamond(n: Int, c: FloatArray): Float =
        JavaDiamond.pauliDiagonalDiamond(n, c)

    /**
     * Calls the C function rm_diamond_pauli_channel_diamond.
     *
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliChannelDiamond(n: Int, p: DoubleArray, q: DoubleArray): Double =
        JavaDiamond.pauliChannelDiamond(n, p, q)

    /**
     * Calls the C function rm_diamond_pauli_channel_diamond_f32.
     *
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliChannelDiamond(n: Int, p: FloatArray, q: FloatArray): Float =
        JavaDiamond.pauliChannelDiamond(n, p, q)

    /**
     * Calls the C function rm_diamond_qubit_ptm_diamond.
     *
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun qubitPtmDiamond(a: DoubleArray, b: DoubleArray): Double =
        JavaDiamond.qubitPtmDiamond(a, b)

    /**
     * Calls the C function rm_diamond_qubit_ptm_diamond_f32.
     *
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun qubitPtmDiamond(a: FloatArray, b: FloatArray): Float =
        JavaDiamond.qubitPtmDiamond(a, b)

    /**
     * Calls the C function rm_diamond_depolarizing_diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun depolarizingDiamond(d: Int, p: Double, q: Double): Double =
        JavaDiamond.depolarizingDiamond(d, p, q)

    /**
     * Calls the C function rm_diamond_depolarizing_diamond_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun depolarizingDiamond(d: Int, p: Float, q: Float): Float =
        JavaDiamond.depolarizingDiamond(d, p, q)

    /**
     * Calls the C function rm_diamond_unitary_diamond_from_phases.
     *
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiamondFromPhases(phases: DoubleArray): Double =
        JavaDiamond.unitaryDiamondFromPhases(phases)

    /**
     * Calls the C function rm_diamond_unitary_diamond_from_phases_f32.
     *
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiamondFromPhases(phases: FloatArray): Float =
        JavaDiamond.unitaryDiamondFromPhases(phases)

    /**
     * Calls the C function rm_diamond_unitary_diamond_qubit.
     *
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiamondQubit(u: DoubleArray, v: DoubleArray): Double =
        JavaDiamond.unitaryDiamondQubit(u, v)

    /**
     * Calls the C function rm_diamond_unitary_diamond_qubit_f32.
     *
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiamondQubit(u: FloatArray, v: FloatArray): Float =
        JavaDiamond.unitaryDiamondQubit(u, v)

    /**
     * Calls the C function rm_diamond_unitary_discrimination_from_phases.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiscriminationFromPhases(prior: Double = 0.5, phases: DoubleArray): Double =
        JavaDiamond.unitaryDiscriminationFromPhases(prior, phases)

    /**
     * Calls the C function rm_diamond_unitary_discrimination_from_phases_f32.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiscriminationFromPhases(prior: Float = 0.5f, phases: FloatArray): Float =
        JavaDiamond.unitaryDiscriminationFromPhases(prior, phases)

    /**
     * Calls the C function rm_diamond_unitary_discrimination_qubit.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiscriminationQubit(prior: Double = 0.5, u: DoubleArray, v: DoubleArray): Double =
        JavaDiamond.unitaryDiscriminationQubit(prior, u, v)

    /**
     * Calls the C function rm_diamond_unitary_discrimination_qubit_f32.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiscriminationQubit(prior: Float = 0.5f, u: FloatArray, v: FloatArray): Float =
        JavaDiamond.unitaryDiscriminationQubit(prior, u, v)

    /**
     * Calls the C function rm_diamond_hermitian_eigenvalues.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun hermitianEigenvalues(d: Int, a: DoubleArray): DoubleArray =
        JavaDiamond.hermitianEigenvalues(d, a)

    /**
     * Calls the C function rm_diamond_hermitian_eigenvalues_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun hermitianEigenvalues(d: Int, a: FloatArray): FloatArray =
        JavaDiamond.hermitianEigenvalues(d, a)

    /**
     * Calls the C function rm_diamond_hermitian_eigen.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun hermitianEigen(d: Int, a: DoubleArray): Eigen<DoubleArray> =
        JavaDiamond.hermitianEigen(d, a).let { Eigen(it.values(), it.vectors()) }

    /**
     * Calls the C function rm_diamond_hermitian_eigen_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun hermitianEigen(d: Int, a: FloatArray): Eigen<FloatArray> =
        JavaDiamond.hermitianEigen(d, a).let { Eigen(it.values(), it.vectors()) }

    /**
     * Calls the C function rm_diamond_psd_sqrt.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun psdSqrt(d: Int, a: DoubleArray): DoubleArray =
        JavaDiamond.psdSqrt(d, a)

    /**
     * Calls the C function rm_diamond_psd_sqrt_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun psdSqrt(d: Int, a: FloatArray): FloatArray =
        JavaDiamond.psdSqrt(d, a)

    /**
     * Calls the C function rm_diamond_trace_norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun traceNorm(d: Int, a: DoubleArray): Double =
        JavaDiamond.traceNorm(d, a)

    /**
     * Calls the C function rm_diamond_trace_norm_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun traceNorm(d: Int, a: FloatArray): Float =
        JavaDiamond.traceNorm(d, a)

    /**
     * Calls the C function rm_diamond_operator_norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun operatorNorm(d: Int, a: DoubleArray): Double =
        JavaDiamond.operatorNorm(d, a)

    /**
     * Calls the C function rm_diamond_operator_norm_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun operatorNorm(d: Int, a: FloatArray): Float =
        JavaDiamond.operatorNorm(d, a)

    /**
     * Calls the C function rm_diamond_helstrom_success.
     * The default prior is one half.
     *
     * @param d the size argument d of the C function; not negative
     * @param prior the number prior
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun helstromSuccess(d: Int, prior: Double = 0.5, rho: DoubleArray, sigma: DoubleArray): Double =
        JavaDiamond.helstromSuccess(d, prior, rho, sigma)

    /**
     * Calls the C function rm_diamond_helstrom_success_f32.
     * The default prior is one half.
     *
     * @param d the size argument d of the C function; not negative
     * @param prior the number prior
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun helstromSuccess(d: Int, prior: Float = 0.5f, rho: FloatArray, sigma: FloatArray): Float =
        JavaDiamond.helstromSuccess(d, prior, rho, sigma)

    /**
     * Calls the C function rm_diamond_choi_from_kraus.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param kraus complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun choiFromKraus(dIn: Int, dOut: Int, kraus: DoubleArray): DoubleArray =
        JavaDiamond.choiFromKraus(dIn, dOut, kraus)

    /**
     * Calls the C function rm_diamond_choi_from_kraus_f32.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param kraus complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun choiFromKraus(dIn: Int, dOut: Int, kraus: FloatArray): FloatArray =
        JavaDiamond.choiFromKraus(dIn, dOut, kraus)

    /**
     * Calls the C function rm_diamond_choi_of_unitary.
     *
     * @param d the size argument d of the C function; not negative
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun choiOfUnitary(d: Int, u: DoubleArray): DoubleArray =
        JavaDiamond.choiOfUnitary(d, u)

    /**
     * Calls the C function rm_diamond_choi_of_unitary_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun choiOfUnitary(d: Int, u: FloatArray): FloatArray =
        JavaDiamond.choiOfUnitary(d, u)

    /**
     * Calls the C function rm_diamond_choi_output_trace.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun choiOutputTrace(dIn: Int, dOut: Int, j: DoubleArray): DoubleArray =
        JavaDiamond.choiOutputTrace(dIn, dOut, j)

    /**
     * Calls the C function rm_diamond_choi_output_trace_f32.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun choiOutputTrace(dIn: Int, dOut: Int, j: FloatArray): FloatArray =
        JavaDiamond.choiOutputTrace(dIn, dOut, j)

    /**
     * Calls the C function rm_diamond_diamond_bounds.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondBounds(dIn: Int, dOut: Int, j: DoubleArray): Bounds<Double> =
        JavaDiamond.diamondBounds(dIn, dOut, j).let { Bounds(it.lower(), it.upper()) }

    /**
     * Calls the C function rm_diamond_diamond_bounds_f32.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondBounds(dIn: Int, dOut: Int, j: FloatArray): Bounds<Float> =
        JavaDiamond.diamondBounds(dIn, dOut, j).let { Bounds(it.lower(), it.upper()) }

    /**
     * Calls the C function rm_diamond_diamond_distance_bounds.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j1 complex numbers as pairs re, im in row-major order; the length is even
     * @param j2 complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondDistanceBounds(dIn: Int, dOut: Int, j1: DoubleArray, j2: DoubleArray): Bounds<Double> =
        JavaDiamond.diamondDistanceBounds(dIn, dOut, j1, j2).let { Bounds(it.lower(), it.upper()) }

    /**
     * Calls the C function rm_diamond_diamond_distance_bounds_f32.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j1 complex numbers as pairs re, im in row-major order; the length is even
     * @param j2 complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondDistanceBounds(dIn: Int, dOut: Int, j1: FloatArray, j2: FloatArray): Bounds<Float> =
        JavaDiamond.diamondDistanceBounds(dIn, dOut, j1, j2).let { Bounds(it.lower(), it.upper()) }

    /**
     * Calls the C function rm_diamond_diamond_lower_at.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondLowerAt(dIn: Int, dOut: Int, j: DoubleArray, sigma: DoubleArray): Double =
        JavaDiamond.diamondLowerAt(dIn, dOut, j, sigma)

    /**
     * Calls the C function rm_diamond_diamond_lower_at_f32.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondLowerAt(dIn: Int, dOut: Int, j: FloatArray, sigma: FloatArray): Float =
        JavaDiamond.diamondLowerAt(dIn, dOut, j, sigma)

    /**
     * Calls the C function rm_diamond_diamond_lower_product.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param ket complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondLowerProduct(dIn: Int, dOut: Int, j: DoubleArray, ket: DoubleArray): Double =
        JavaDiamond.diamondLowerProduct(dIn, dOut, j, ket)

    /**
     * Calls the C function rm_diamond_diamond_lower_product_f32.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param ket complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun diamondLowerProduct(dIn: Int, dOut: Int, j: FloatArray, ket: FloatArray): Float =
        JavaDiamond.diamondLowerProduct(dIn, dOut, j, ket)

    /**
     * Calls the C function rm_diamond_pauli_twirl.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliTwirl(n: Int, j: DoubleArray): DoubleArray =
        JavaDiamond.pauliTwirl(n, j)

    /**
     * Calls the C function rm_diamond_pauli_twirl_f32.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliTwirl(n: Int, j: FloatArray): FloatArray =
        JavaDiamond.pauliTwirl(n, j)

    /**
     * Calls the C function rm_diamond_average_gate_fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun averageGateFidelity(d: Int, j: DoubleArray): Double =
        JavaDiamond.averageGateFidelity(d, j)

    /**
     * Calls the C function rm_diamond_average_gate_fidelity_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun averageGateFidelity(d: Int, j: FloatArray): Float =
        JavaDiamond.averageGateFidelity(d, j)

    /**
     * Calls the C function rm_diamond_schatten_norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @param p the number p
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun schattenNorm(d: Int, a: DoubleArray, p: Double): Double =
        JavaDiamond.schattenNorm(d, a, p)

    /**
     * Calls the C function rm_diamond_schatten_norm_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @param p the number p
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun schattenNorm(d: Int, a: FloatArray, p: Float): Float =
        JavaDiamond.schattenNorm(d, a, p)

    /**
     * Calls the C function rm_diamond_state_fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun stateFidelity(d: Int, rho: DoubleArray, sigma: DoubleArray): Double =
        JavaDiamond.stateFidelity(d, rho, sigma)

    /**
     * Calls the C function rm_diamond_state_fidelity_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun stateFidelity(d: Int, rho: FloatArray, sigma: FloatArray): Float =
        JavaDiamond.stateFidelity(d, rho, sigma)

    /**
     * Calls the C function rm_diamond_weyl_channel_diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun weylChannelDiamond(d: Int, p: DoubleArray, q: DoubleArray): Double =
        JavaDiamond.weylChannelDiamond(d, p, q)

    /**
     * Calls the C function rm_diamond_weyl_channel_diamond_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun weylChannelDiamond(d: Int, p: FloatArray, q: FloatArray): Float =
        JavaDiamond.weylChannelDiamond(d, p, q)

    /**
     * Calls the C function rm_diamond_dephasing_diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun dephasingDiamond(d: Int, p: Double, q: Double): Double =
        JavaDiamond.dephasingDiamond(d, p, q)

    /**
     * Calls the C function rm_diamond_dephasing_diamond_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun dephasingDiamond(d: Int, p: Float, q: Float): Float =
        JavaDiamond.dephasingDiamond(d, p, q)

    /**
     * Calls the C function rm_diamond_weyl_channel_choi.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun weylChannelChoi(d: Int, p: DoubleArray): DoubleArray =
        JavaDiamond.weylChannelChoi(d, p)

    /**
     * Calls the C function rm_diamond_weyl_channel_choi_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun weylChannelChoi(d: Int, p: FloatArray): FloatArray =
        JavaDiamond.weylChannelChoi(d, p)

    /**
     * Calls the C function rm_diamond_pauli_transfer_matrix.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliTransferMatrix(n: Int, j: DoubleArray): DoubleArray =
        JavaDiamond.pauliTransferMatrix(n, j)

    /**
     * Calls the C function rm_diamond_pauli_transfer_matrix_f32.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliTransferMatrix(n: Int, j: FloatArray): FloatArray =
        JavaDiamond.pauliTransferMatrix(n, j)

    /**
     * Calls the C function rm_diamond_process_fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun processFidelity(d: Int, j: DoubleArray): Double =
        JavaDiamond.processFidelity(d, j)

    /**
     * Calls the C function rm_diamond_process_fidelity_f32.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun processFidelity(d: Int, j: FloatArray): Float =
        JavaDiamond.processFidelity(d, j)

    /**
     * Calls the C function rm_diamond_unitarity.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitarity(n: Int, j: DoubleArray): Double =
        JavaDiamond.unitarity(n, j)

    /**
     * Calls the C function rm_diamond_unitarity_f32.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitarity(n: Int, j: FloatArray): Float =
        JavaDiamond.unitarity(n, j)

    /**
     * Calls the C function rm_diamond_unitary_diamond_copies_from_phases.
     *
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiamondCopiesFromPhases(phases: DoubleArray, copies: Long): Double =
        JavaDiamond.unitaryDiamondCopiesFromPhases(phases, copies)

    /**
     * Calls the C function rm_diamond_unitary_diamond_copies_from_phases_f32.
     *
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiamondCopiesFromPhases(phases: FloatArray, copies: Long): Float =
        JavaDiamond.unitaryDiamondCopiesFromPhases(phases, copies)

    /**
     * Calls the C function rm_diamond_unitary_discrimination_copies_from_phases.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiscriminationCopiesFromPhases(prior: Double = 0.5, phases: DoubleArray, copies: Long): Double =
        JavaDiamond.unitaryDiscriminationCopiesFromPhases(prior, phases, copies)

    /**
     * Calls the C function rm_diamond_unitary_discrimination_copies_from_phases_f32.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun unitaryDiscriminationCopiesFromPhases(prior: Float = 0.5f, phases: FloatArray, copies: Long): Float =
        JavaDiamond.unitaryDiscriminationCopiesFromPhases(prior, phases, copies)

    /**
     * Calls the C function rm_diamond_copies_for_perfect_discrimination.
     *
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun copiesForPerfectDiscrimination(phases: DoubleArray): Long =
        JavaDiamond.copiesForPerfectDiscrimination(phases)

    /**
     * Calls the C function rm_diamond_copies_for_perfect_discrimination_f32.
     *
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun copiesForPerfectDiscrimination(phases: FloatArray): Long =
        JavaDiamond.copiesForPerfectDiscrimination(phases)

    /**
     * Calls the C function rm_diamond_pauli_channel_discrimination.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliChannelDiscrimination(prior: Double = 0.5, n: Int, p: DoubleArray, q: DoubleArray): Double =
        JavaDiamond.pauliChannelDiscrimination(prior, n, p, q)

    /**
     * Calls the C function rm_diamond_pauli_channel_discrimination_f32.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun pauliChannelDiscrimination(prior: Float = 0.5f, n: Int, p: FloatArray, q: FloatArray): Float =
        JavaDiamond.pauliChannelDiscrimination(prior, n, p, q)

    /**
     * Calls the C function rm_diamond_depolarizing_discrimination.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun depolarizingDiscrimination(prior: Double = 0.5, d: Int, p: Double, q: Double): Double =
        JavaDiamond.depolarizingDiscrimination(prior, d, p, q)

    /**
     * Calls the C function rm_diamond_depolarizing_discrimination_f32.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun depolarizingDiscrimination(prior: Float = 0.5f, d: Int, p: Float, q: Float): Float =
        JavaDiamond.depolarizingDiscrimination(prior, d, p, q)

    /**
     * Calls the C function rm_diamond_qubit_ptm_discrimination.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun qubitPtmDiscrimination(prior: Double = 0.5, a: DoubleArray, b: DoubleArray): Double =
        JavaDiamond.qubitPtmDiscrimination(prior, a, b)

    /**
     * Calls the C function rm_diamond_qubit_ptm_discrimination_f32.
     * The default prior is one half.
     *
     * @param prior the number prior
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    fun qubitPtmDiscrimination(prior: Float = 0.5f, a: FloatArray, b: FloatArray): Float =
        JavaDiamond.qubitPtmDiscrimination(prior, a, b)
}
