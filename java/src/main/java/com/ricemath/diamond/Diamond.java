package com.ricemath.diamond;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;

/**
 * Quantum channel distances. Every method calls the C library once and keeps no memory after the call.
 * Each function has a form for {@code double} and a form for {@code float}. A complex array is a
 * {@code double[]} or {@code float[]} of pairs re, im; a matrix is row-major. The generated methods
 * are written by {@code java/gen_methods.py} from the C header.
 */
public final class Diamond {
    private Diamond() {
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Calls the C function rm_diamond_pauli_diagonal_diamond (64-bit floats): pauli diagonal diamond.
     *
     * @param n the size argument n of the C function; not negative
     * @param c the real numbers c
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double pauliDiagonalDiamond(int n, double[] c) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_pauli_diagonal_diamond", Native.size("n", n), Native.in(arena, c), (long) c.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_diagonal_diamond_f32 (32-bit floats): pauli diagonal diamond.
     *
     * @param n the size argument n of the C function; not negative
     * @param c the real numbers c
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float pauliDiagonalDiamond(int n, float[] c) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_pauli_diagonal_diamond_f32", Native.size("n", n), Native.in(arena, c), (long) c.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_channel_diamond (64-bit floats): pauli channel diamond.
     *
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double pauliChannelDiamond(int n, double[] p, double[] q) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_pauli_channel_diamond", Native.size("n", n), Native.in(arena, p), (long) p.length, Native.in(arena, q), (long) q.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_channel_diamond_f32 (32-bit floats): pauli channel diamond.
     *
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float pauliChannelDiamond(int n, float[] p, float[] q) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_pauli_channel_diamond_f32", Native.size("n", n), Native.in(arena, p), (long) p.length, Native.in(arena, q), (long) q.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_qubit_ptm_diamond (64-bit floats): qubit ptm diamond.
     *
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double qubitPtmDiamond(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_qubit_ptm_diamond", Native.in(arena, a), (long) a.length, Native.in(arena, b), (long) b.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_qubit_ptm_diamond_f32 (32-bit floats): qubit ptm diamond.
     *
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float qubitPtmDiamond(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_qubit_ptm_diamond_f32", Native.in(arena, a), (long) a.length, Native.in(arena, b), (long) b.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_depolarizing_diamond (64-bit floats): depolarizing diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double depolarizingDiamond(int d, double p, double q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_depolarizing_diamond", Native.size("d", d), p, q, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_depolarizing_diamond_f32 (32-bit floats): depolarizing diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float depolarizingDiamond(int d, float p, float q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_depolarizing_diamond_f32", Native.size("d", d), p, q, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_diamond_from_phases (64-bit floats): unitary diamond from phases.
     *
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double unitaryDiamondFromPhases(double[] phases) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_unitary_diamond_from_phases", Native.in(arena, phases), (long) phases.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_diamond_from_phases_f32 (32-bit floats): unitary diamond from phases.
     *
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float unitaryDiamondFromPhases(float[] phases) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_unitary_diamond_from_phases_f32", Native.in(arena, phases), (long) phases.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_diamond_qubit (64-bit floats): unitary diamond qubit.
     *
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double unitaryDiamondQubit(double[] u, double[] v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_unitary_diamond_qubit", Native.in(arena, u), Native.pairs("u", u.length), Native.in(arena, v), Native.pairs("v", v.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_diamond_qubit_f32 (32-bit floats): unitary diamond qubit.
     *
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float unitaryDiamondQubit(float[] u, float[] v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_unitary_diamond_qubit_f32", Native.in(arena, u), Native.pairs("u", u.length), Native.in(arena, v), Native.pairs("v", v.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_discrimination_from_phases (64-bit floats): unitary discrimination from phases.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double unitaryDiscriminationFromPhases(double prior, double[] phases) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_unitary_discrimination_from_phases", prior, Native.in(arena, phases), (long) phases.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_discrimination_from_phases_f32 (32-bit floats): unitary discrimination from phases.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float unitaryDiscriminationFromPhases(float prior, float[] phases) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_unitary_discrimination_from_phases_f32", prior, Native.in(arena, phases), (long) phases.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_discrimination_qubit (64-bit floats): unitary discrimination qubit.
     *
     * @param prior the number prior
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double unitaryDiscriminationQubit(double prior, double[] u, double[] v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_unitary_discrimination_qubit", prior, Native.in(arena, u), Native.pairs("u", u.length), Native.in(arena, v), Native.pairs("v", v.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_discrimination_qubit_f32 (32-bit floats): unitary discrimination qubit.
     *
     * @param prior the number prior
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @param v complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float unitaryDiscriminationQubit(float prior, float[] u, float[] v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_unitary_discrimination_qubit_f32", prior, Native.in(arena, u), Native.pairs("u", u.length), Native.in(arena, v), Native.pairs("v", v.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_hermitian_eigenvalues (64-bit floats): hermitian eigenvalues.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] hermitianEigenvalues(int d, double[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long valuesLen = d;
            MemorySegment segValues = Native.alloc(arena, valuesLen * 8);
            Native.call(arena, "rm_diamond_hermitian_eigenvalues", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segValues, valuesLen);
            return Native.readD(segValues, valuesLen);
        }
    }

    /**
     * Calls the C function rm_diamond_hermitian_eigenvalues_f32 (32-bit floats): hermitian eigenvalues.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] hermitianEigenvalues(int d, float[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long valuesLen = d;
            MemorySegment segValues = Native.alloc(arena, valuesLen * 4);
            Native.call(arena, "rm_diamond_hermitian_eigenvalues_f32", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segValues, valuesLen);
            return Native.readF(segValues, valuesLen);
        }
    }

    /**
     * Calls the C function rm_diamond_hermitian_eigen (64-bit floats): hermitian eigen.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the eigenvalues and the eigenvectors
     * @throws DiamondException when the C library rejects the input
     */
    public static Eigen hermitianEigen(int d, double[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long valuesLen = d;
            MemorySegment segValues = Native.alloc(arena, valuesLen * 8);
            long vectorsLen = Native.mul(d, d);
            MemorySegment segVectors = Native.alloc(arena, vectorsLen * 16);
            Native.call(arena, "rm_diamond_hermitian_eigen", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segValues, valuesLen, segVectors, vectorsLen);
            return new Eigen(Native.readD(segValues, valuesLen), Native.readD(segVectors, vectorsLen * 2));
        }
    }

    /**
     * Calls the C function rm_diamond_hermitian_eigen_f32 (32-bit floats): hermitian eigen.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the eigenvalues and the eigenvectors
     * @throws DiamondException when the C library rejects the input
     */
    public static EigenF32 hermitianEigen(int d, float[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long valuesLen = d;
            MemorySegment segValues = Native.alloc(arena, valuesLen * 4);
            long vectorsLen = Native.mul(d, d);
            MemorySegment segVectors = Native.alloc(arena, vectorsLen * 8);
            Native.call(arena, "rm_diamond_hermitian_eigen_f32", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segValues, valuesLen, segVectors, vectorsLen);
            return new EigenF32(Native.readF(segValues, valuesLen), Native.readF(segVectors, vectorsLen * 2));
        }
    }

    /**
     * Calls the C function rm_diamond_psd_sqrt (64-bit floats): psd sqrt.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] psdSqrt(int d, double[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(d, d);
            MemorySegment segOut = Native.alloc(arena, outLen * 16);
            Native.call(arena, "rm_diamond_psd_sqrt", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segOut, outLen);
            return Native.readD(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_psd_sqrt_f32 (32-bit floats): psd sqrt.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] psdSqrt(int d, float[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(d, d);
            MemorySegment segOut = Native.alloc(arena, outLen * 8);
            Native.call(arena, "rm_diamond_psd_sqrt_f32", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segOut, outLen);
            return Native.readF(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_trace_norm (64-bit floats): trace norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double traceNorm(int d, double[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_trace_norm", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_trace_norm_f32 (32-bit floats): trace norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float traceNorm(int d, float[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_trace_norm_f32", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_operator_norm (64-bit floats): operator norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double operatorNorm(int d, double[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_operator_norm", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_operator_norm_f32 (32-bit floats): operator norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float operatorNorm(int d, float[] a) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_operator_norm_f32", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_helstrom_success (64-bit floats): helstrom success.
     *
     * @param d the size argument d of the C function; not negative
     * @param prior the number prior
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double helstromSuccess(int d, double prior, double[] rho, double[] sigma) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_helstrom_success", Native.size("d", d), prior, Native.in(arena, rho), Native.pairs("rho", rho.length), Native.in(arena, sigma), Native.pairs("sigma", sigma.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_helstrom_success_f32 (32-bit floats): helstrom success.
     *
     * @param d the size argument d of the C function; not negative
     * @param prior the number prior
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float helstromSuccess(int d, float prior, float[] rho, float[] sigma) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_helstrom_success_f32", Native.size("d", d), prior, Native.in(arena, rho), Native.pairs("rho", rho.length), Native.in(arena, sigma), Native.pairs("sigma", sigma.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_choi_from_kraus (64-bit floats): choi from kraus.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param kraus complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] choiFromKraus(int dIn, int dOut, double[] kraus) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(Native.mul(dIn, dOut), Native.mul(dIn, dOut));
            MemorySegment segOut = Native.alloc(arena, outLen * 16);
            Native.call(arena, "rm_diamond_choi_from_kraus", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, kraus), Native.pairs("kraus", kraus.length), segOut, outLen);
            return Native.readD(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_choi_from_kraus_f32 (32-bit floats): choi from kraus.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param kraus complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] choiFromKraus(int dIn, int dOut, float[] kraus) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(Native.mul(dIn, dOut), Native.mul(dIn, dOut));
            MemorySegment segOut = Native.alloc(arena, outLen * 8);
            Native.call(arena, "rm_diamond_choi_from_kraus_f32", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, kraus), Native.pairs("kraus", kraus.length), segOut, outLen);
            return Native.readF(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_choi_of_unitary (64-bit floats): choi of unitary.
     *
     * @param d the size argument d of the C function; not negative
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] choiOfUnitary(int d, double[] u) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(Native.mul(d, d), Native.mul(d, d));
            MemorySegment segOut = Native.alloc(arena, outLen * 16);
            Native.call(arena, "rm_diamond_choi_of_unitary", Native.size("d", d), Native.in(arena, u), Native.pairs("u", u.length), segOut, outLen);
            return Native.readD(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_choi_of_unitary_f32 (32-bit floats): choi of unitary.
     *
     * @param d the size argument d of the C function; not negative
     * @param u complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] choiOfUnitary(int d, float[] u) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(Native.mul(d, d), Native.mul(d, d));
            MemorySegment segOut = Native.alloc(arena, outLen * 8);
            Native.call(arena, "rm_diamond_choi_of_unitary_f32", Native.size("d", d), Native.in(arena, u), Native.pairs("u", u.length), segOut, outLen);
            return Native.readF(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_choi_output_trace (64-bit floats): choi output trace.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] choiOutputTrace(int dIn, int dOut, double[] j) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(dIn, dIn);
            MemorySegment segOut = Native.alloc(arena, outLen * 16);
            Native.call(arena, "rm_diamond_choi_output_trace", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), segOut, outLen);
            return Native.readD(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_choi_output_trace_f32 (32-bit floats): choi output trace.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] choiOutputTrace(int dIn, int dOut, float[] j) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(dIn, dIn);
            MemorySegment segOut = Native.alloc(arena, outLen * 8);
            Native.call(arena, "rm_diamond_choi_output_trace_f32", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), segOut, outLen);
            return Native.readF(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_bounds (64-bit floats): diamond bounds.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the lower and the upper bound
     * @throws DiamondException when the C library rejects the input
     */
    public static Bounds diamondBounds(int dIn, int dOut, double[] j) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 16);
            Native.call(arena, "rm_diamond_diamond_bounds", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return new Bounds(Native.readD(segOut, 2)[0], Native.readD(segOut, 2)[1]);
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_bounds_f32 (32-bit floats): diamond bounds.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the lower and the upper bound
     * @throws DiamondException when the C library rejects the input
     */
    public static BoundsF32 diamondBounds(int dIn, int dOut, float[] j) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_diamond_bounds_f32", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return new BoundsF32(Native.readF(segOut, 2)[0], Native.readF(segOut, 2)[1]);
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_distance_bounds (64-bit floats): diamond distance bounds.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j1 complex numbers as pairs re, im in row-major order; the length is even
     * @param j2 complex numbers as pairs re, im in row-major order; the length is even
     * @return the lower and the upper bound
     * @throws DiamondException when the C library rejects the input
     */
    public static Bounds diamondDistanceBounds(int dIn, int dOut, double[] j1, double[] j2) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 16);
            Native.call(arena, "rm_diamond_diamond_distance_bounds", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j1), Native.pairs("j1", j1.length), Native.in(arena, j2), Native.pairs("j2", j2.length), segOut);
            return new Bounds(Native.readD(segOut, 2)[0], Native.readD(segOut, 2)[1]);
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_distance_bounds_f32 (32-bit floats): diamond distance bounds.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j1 complex numbers as pairs re, im in row-major order; the length is even
     * @param j2 complex numbers as pairs re, im in row-major order; the length is even
     * @return the lower and the upper bound
     * @throws DiamondException when the C library rejects the input
     */
    public static BoundsF32 diamondDistanceBounds(int dIn, int dOut, float[] j1, float[] j2) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_diamond_distance_bounds_f32", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j1), Native.pairs("j1", j1.length), Native.in(arena, j2), Native.pairs("j2", j2.length), segOut);
            return new BoundsF32(Native.readF(segOut, 2)[0], Native.readF(segOut, 2)[1]);
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_lower_at (64-bit floats): diamond lower at.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double diamondLowerAt(int dIn, int dOut, double[] j, double[] sigma) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_diamond_lower_at", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), Native.in(arena, sigma), Native.pairs("sigma", sigma.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_lower_at_f32 (32-bit floats): diamond lower at.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float diamondLowerAt(int dIn, int dOut, float[] j, float[] sigma) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_diamond_lower_at_f32", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), Native.in(arena, sigma), Native.pairs("sigma", sigma.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_lower_product (64-bit floats): diamond lower product.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param ket complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double diamondLowerProduct(int dIn, int dOut, double[] j, double[] ket) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_diamond_lower_product", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), Native.in(arena, ket), Native.pairs("ket", ket.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_diamond_lower_product_f32 (32-bit floats): diamond lower product.
     *
     * @param dIn the size argument d_in of the C function; not negative
     * @param dOut the size argument d_out of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @param ket complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float diamondLowerProduct(int dIn, int dOut, float[] j, float[] ket) {
        Native.check("d_in", dIn);
        Native.check("d_out", dOut);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_diamond_lower_product_f32", Native.size("d_in", dIn), Native.size("d_out", dOut), Native.in(arena, j), Native.pairs("j", j.length), Native.in(arena, ket), Native.pairs("ket", ket.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_twirl (64-bit floats): pauli twirl.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] pauliTwirl(int n, double[] j) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.pow(4, n);
            MemorySegment segOut = Native.alloc(arena, outLen * 8);
            Native.call(arena, "rm_diamond_pauli_twirl", Native.size("n", n), Native.in(arena, j), Native.pairs("j", j.length), segOut, outLen);
            return Native.readD(segOut, outLen);
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_twirl_f32 (32-bit floats): pauli twirl.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] pauliTwirl(int n, float[] j) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.pow(4, n);
            MemorySegment segOut = Native.alloc(arena, outLen * 4);
            Native.call(arena, "rm_diamond_pauli_twirl_f32", Native.size("n", n), Native.in(arena, j), Native.pairs("j", j.length), segOut, outLen);
            return Native.readF(segOut, outLen);
        }
    }

    /**
     * Calls the C function rm_diamond_average_gate_fidelity (64-bit floats): average gate fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double averageGateFidelity(int d, double[] j) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_average_gate_fidelity", Native.size("d", d), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_average_gate_fidelity_f32 (32-bit floats): average gate fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float averageGateFidelity(int d, float[] j) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_average_gate_fidelity_f32", Native.size("d", d), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_schatten_norm (64-bit floats): schatten norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @param p the number p
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double schattenNorm(int d, double[] a, double p) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_schatten_norm", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), p, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_schatten_norm_f32 (32-bit floats): schatten norm.
     *
     * @param d the size argument d of the C function; not negative
     * @param a complex numbers as pairs re, im in row-major order; the length is even
     * @param p the number p
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float schattenNorm(int d, float[] a, float p) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_schatten_norm_f32", Native.size("d", d), Native.in(arena, a), Native.pairs("a", a.length), p, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_state_fidelity (64-bit floats): state fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double stateFidelity(int d, double[] rho, double[] sigma) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_state_fidelity", Native.size("d", d), Native.in(arena, rho), Native.pairs("rho", rho.length), Native.in(arena, sigma), Native.pairs("sigma", sigma.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_state_fidelity_f32 (32-bit floats): state fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param rho complex numbers as pairs re, im in row-major order; the length is even
     * @param sigma complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float stateFidelity(int d, float[] rho, float[] sigma) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_state_fidelity_f32", Native.size("d", d), Native.in(arena, rho), Native.pairs("rho", rho.length), Native.in(arena, sigma), Native.pairs("sigma", sigma.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_weyl_channel_diamond (64-bit floats): weyl channel diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double weylChannelDiamond(int d, double[] p, double[] q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_weyl_channel_diamond", Native.size("d", d), Native.in(arena, p), (long) p.length, Native.in(arena, q), (long) q.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_weyl_channel_diamond_f32 (32-bit floats): weyl channel diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float weylChannelDiamond(int d, float[] p, float[] q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_weyl_channel_diamond_f32", Native.size("d", d), Native.in(arena, p), (long) p.length, Native.in(arena, q), (long) q.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_dephasing_diamond (64-bit floats): dephasing diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double dephasingDiamond(int d, double p, double q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_dephasing_diamond", Native.size("d", d), p, q, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_dephasing_diamond_f32 (32-bit floats): dephasing diamond.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float dephasingDiamond(int d, float p, float q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_dephasing_diamond_f32", Native.size("d", d), p, q, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_weyl_channel_choi (64-bit floats): weyl channel choi.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] weylChannelChoi(int d, double[] p) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(Native.mul(d, d), Native.mul(d, d));
            MemorySegment segOut = Native.alloc(arena, outLen * 16);
            Native.call(arena, "rm_diamond_weyl_channel_choi", Native.size("d", d), Native.in(arena, p), (long) p.length, segOut, outLen);
            return Native.readD(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_weyl_channel_choi_f32 (32-bit floats): weyl channel choi.
     *
     * @param d the size argument d of the C function; not negative
     * @param p the real numbers p
     * @return the result array; complex numbers as pairs re, im
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] weylChannelChoi(int d, float[] p) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.mul(Native.mul(d, d), Native.mul(d, d));
            MemorySegment segOut = Native.alloc(arena, outLen * 8);
            Native.call(arena, "rm_diamond_weyl_channel_choi_f32", Native.size("d", d), Native.in(arena, p), (long) p.length, segOut, outLen);
            return Native.readF(segOut, outLen * 2);
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_transfer_matrix (64-bit floats): pauli transfer matrix.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array
     * @throws DiamondException when the C library rejects the input
     */
    public static double[] pauliTransferMatrix(int n, double[] j) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.pow(16, n);
            MemorySegment segOut = Native.alloc(arena, outLen * 8);
            Native.call(arena, "rm_diamond_pauli_transfer_matrix", Native.size("n", n), Native.in(arena, j), Native.pairs("j", j.length), segOut, outLen);
            return Native.readD(segOut, outLen);
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_transfer_matrix_f32 (32-bit floats): pauli transfer matrix.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result array
     * @throws DiamondException when the C library rejects the input
     */
    public static float[] pauliTransferMatrix(int n, float[] j) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            long outLen = Native.pow(16, n);
            MemorySegment segOut = Native.alloc(arena, outLen * 4);
            Native.call(arena, "rm_diamond_pauli_transfer_matrix_f32", Native.size("n", n), Native.in(arena, j), Native.pairs("j", j.length), segOut, outLen);
            return Native.readF(segOut, outLen);
        }
    }

    /**
     * Calls the C function rm_diamond_process_fidelity (64-bit floats): process fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double processFidelity(int d, double[] j) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_process_fidelity", Native.size("d", d), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_process_fidelity_f32 (32-bit floats): process fidelity.
     *
     * @param d the size argument d of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float processFidelity(int d, float[] j) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_process_fidelity_f32", Native.size("d", d), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitarity (64-bit floats): unitarity.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double unitarity(int n, double[] j) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_unitarity", Native.size("n", n), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitarity_f32 (32-bit floats): unitarity.
     *
     * @param n the size argument n of the C function; not negative
     * @param j complex numbers as pairs re, im in row-major order; the length is even
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float unitarity(int n, float[] j) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_unitarity_f32", Native.size("n", n), Native.in(arena, j), Native.pairs("j", j.length), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_diamond_copies_from_phases (64-bit floats): unitary diamond copies from phases.
     *
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double unitaryDiamondCopiesFromPhases(double[] phases, long copies) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_unitary_diamond_copies_from_phases", Native.in(arena, phases), (long) phases.length, Native.u32("copies", copies), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_diamond_copies_from_phases_f32 (32-bit floats): unitary diamond copies from phases.
     *
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float unitaryDiamondCopiesFromPhases(float[] phases, long copies) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_unitary_diamond_copies_from_phases_f32", Native.in(arena, phases), (long) phases.length, Native.u32("copies", copies), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_discrimination_copies_from_phases (64-bit floats): unitary discrimination copies from phases.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double unitaryDiscriminationCopiesFromPhases(double prior, double[] phases, long copies) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_unitary_discrimination_copies_from_phases", prior, Native.in(arena, phases), (long) phases.length, Native.u32("copies", copies), segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_unitary_discrimination_copies_from_phases_f32 (32-bit floats): unitary discrimination copies from phases.
     *
     * @param prior the number prior
     * @param phases the real numbers phases
     * @param copies the count copies; from 0 to 4294967295
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float unitaryDiscriminationCopiesFromPhases(float prior, float[] phases, long copies) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_unitary_discrimination_copies_from_phases_f32", prior, Native.in(arena, phases), (long) phases.length, Native.u32("copies", copies), segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_copies_for_perfect_discrimination (64-bit floats): copies for perfect discrimination.
     *
     * @param phases the real numbers phases
     * @return the count
     * @throws DiamondException when the C library rejects the input
     */
    public static long copiesForPerfectDiscrimination(double[] phases) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_copies_for_perfect_discrimination", Native.in(arena, phases), (long) phases.length, segOut);
            return Native.readU32(segOut);
        }
    }

    /**
     * Calls the C function rm_diamond_copies_for_perfect_discrimination_f32 (32-bit floats): copies for perfect discrimination.
     *
     * @param phases the real numbers phases
     * @return the count
     * @throws DiamondException when the C library rejects the input
     */
    public static long copiesForPerfectDiscrimination(float[] phases) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_copies_for_perfect_discrimination_f32", Native.in(arena, phases), (long) phases.length, segOut);
            return Native.readU32(segOut);
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_channel_discrimination (64-bit floats): pauli channel discrimination.
     *
     * @param prior the number prior
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double pauliChannelDiscrimination(double prior, int n, double[] p, double[] q) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_pauli_channel_discrimination", prior, Native.size("n", n), Native.in(arena, p), (long) p.length, Native.in(arena, q), (long) q.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_pauli_channel_discrimination_f32 (32-bit floats): pauli channel discrimination.
     *
     * @param prior the number prior
     * @param n the size argument n of the C function; not negative
     * @param p the real numbers p
     * @param q the real numbers q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float pauliChannelDiscrimination(float prior, int n, float[] p, float[] q) {
        Native.check("n", n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_pauli_channel_discrimination_f32", prior, Native.size("n", n), Native.in(arena, p), (long) p.length, Native.in(arena, q), (long) q.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_depolarizing_discrimination (64-bit floats): depolarizing discrimination.
     *
     * @param prior the number prior
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double depolarizingDiscrimination(double prior, int d, double p, double q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_depolarizing_discrimination", prior, Native.size("d", d), p, q, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_depolarizing_discrimination_f32 (32-bit floats): depolarizing discrimination.
     *
     * @param prior the number prior
     * @param d the size argument d of the C function; not negative
     * @param p the number p
     * @param q the number q
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float depolarizingDiscrimination(float prior, int d, float p, float q) {
        Native.check("d", d);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_depolarizing_discrimination_f32", prior, Native.size("d", d), p, q, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_qubit_ptm_discrimination (64-bit floats): qubit ptm discrimination.
     *
     * @param prior the number prior
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static double qubitPtmDiscrimination(double prior, double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 8);
            Native.call(arena, "rm_diamond_qubit_ptm_discrimination", prior, Native.in(arena, a), (long) a.length, Native.in(arena, b), (long) b.length, segOut);
            return Native.readD(segOut, 1)[0];
        }
    }

    /**
     * Calls the C function rm_diamond_qubit_ptm_discrimination_f32 (32-bit floats): qubit ptm discrimination.
     *
     * @param prior the number prior
     * @param a the real numbers a
     * @param b the real numbers b
     * @return the result
     * @throws DiamondException when the C library rejects the input
     */
    public static float qubitPtmDiscrimination(float prior, float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segOut = Native.alloc(arena, 4);
            Native.call(arena, "rm_diamond_qubit_ptm_discrimination_f32", prior, Native.in(arena, a), (long) a.length, Native.in(arena, b), (long) b.length, segOut);
            return Native.readF(segOut, 1)[0];
        }
    }
}
