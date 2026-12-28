<?php

declare(strict_types=1);

namespace RiceMath\Diamond;

/**
 * Diamond-norm calls of the C library. Every call has an optional last argument `$single`.
 * With `$single = true` the call uses the `float` form of the C function (rm_diamond_..._f32).
 * A complex matrix is a flat list of pairs re, im, row by row.
 */
final class Diamond
{
    /** Return the version text of the C library. */
    public static function version(): string
    {
        $text = Library::ffi()->rm_diamond_version();
        return is_string($text) ? $text : \FFI::string($text);
    }

    private static function mul(int $a, int $b): int
    {
        return $a < 0 || $b < 0 || $a > (1 << 20) || $b > (1 << 20) ? -1 : $a * $b;
    }

    private static function sq(int $a): int
    {
        return $a < 0 ? -1 : self::mul($a, $a);
    }

    private static function pow(int $base, int $n): int
    {
        return $n < 0 || $n > 20 ? -1 : $base ** $n;
    }

    /** Call rm_diamond_pauli_diagonal_diamond, or its _f32 form when `$single` is true. */
    public static function pauliDiagonalDiamond(int $n, array $c, bool $single = false): float
    {
        return Library::call('pauli_diagonal_diamond', $single, [
            ['n', $n, 'n'],
            ['R', $c],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_pauli_channel_diamond, or its _f32 form when `$single` is true. */
    public static function pauliChannelDiamond(int $n, array $p, array $q, bool $single = false): float
    {
        return Library::call('pauli_channel_diamond', $single, [
            ['n', $n, 'n'],
            ['R', $p],
            ['R', $q],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_qubit_ptm_diamond, or its _f32 form when `$single` is true. */
    public static function qubitPtmDiamond(array $a, array $b, bool $single = false): float
    {
        return Library::call('qubit_ptm_diamond', $single, [
            ['R', $a],
            ['R', $b],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_depolarizing_diamond, or its _f32 form when `$single` is true. */
    public static function depolarizingDiamond(int $d, float $p, float $q, bool $single = false): float
    {
        return Library::call('depolarizing_diamond', $single, [
            ['n', $d, 'd'],
            ['r', $p],
            ['r', $q],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_unitary_diamond_from_phases, or its _f32 form when `$single` is true. */
    public static function unitaryDiamondFromPhases(array $phases, bool $single = false): float
    {
        return Library::call('unitary_diamond_from_phases', $single, [
            ['R', $phases],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_unitary_diamond_qubit, or its _f32 form when `$single` is true. */
    public static function unitaryDiamondQubit(array $u, array $v, bool $single = false): float
    {
        return Library::call('unitary_diamond_qubit', $single, [
            ['C', $u, 'u'],
            ['C', $v, 'v'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_unitary_discrimination_from_phases, or its _f32 form when `$single` is true. */
    public static function unitaryDiscriminationFromPhases(array $phases, float $prior = 0.5, bool $single = false): float
    {
        return Library::call('unitary_discrimination_from_phases', $single, [
            ['r', $prior],
            ['R', $phases],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_unitary_discrimination_qubit, or its _f32 form when `$single` is true. */
    public static function unitaryDiscriminationQubit(array $u, array $v, float $prior = 0.5, bool $single = false): float
    {
        return Library::call('unitary_discrimination_qubit', $single, [
            ['r', $prior],
            ['C', $u, 'u'],
            ['C', $v, 'v'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_hermitian_eigenvalues, or its _f32 form when `$single` is true. */
    public static function hermitianEigenvalues(int $d, array $a, bool $single = false): array
    {
        return Library::call('hermitian_eigenvalues', $single, [
            ['n', $d, 'd'],
            ['C', $a, 'a'],
            ['oR', $d, 'd'],
        ])[0];
    }

    /** Call rm_diamond_hermitian_eigen, or its _f32 form when `$single` is true. */
    public static function hermitianEigen(int $d, array $a, bool $single = false): Eigen
    {
        [$values, $vectors] = Library::call('hermitian_eigen', $single, [
            ['n', $d, 'd'],
            ['C', $a, 'a'],
            ['oR', $d, 'd'],
            ['oC', $d * $d, 'd'],
        ]);
        return new Eigen($values, $vectors);
    }

    /** Call rm_diamond_psd_sqrt, or its _f32 form when `$single` is true. */
    public static function psdSqrt(int $d, array $a, bool $single = false): array
    {
        return Library::call('psd_sqrt', $single, [
            ['n', $d, 'd'],
            ['C', $a, 'a'],
            ['oC', $d * $d, 'd'],
        ])[0];
    }

    /** Call rm_diamond_trace_norm, or its _f32 form when `$single` is true. */
    public static function traceNorm(int $d, array $a, bool $single = false): float
    {
        return Library::call('trace_norm', $single, [
            ['n', $d, 'd'],
            ['C', $a, 'a'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_operator_norm, or its _f32 form when `$single` is true. */
    public static function operatorNorm(int $d, array $a, bool $single = false): float
    {
        return Library::call('operator_norm', $single, [
            ['n', $d, 'd'],
            ['C', $a, 'a'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_helstrom_success, or its _f32 form when `$single` is true. */
    public static function helstromSuccess(int $d, array $rho, array $sigma, float $prior = 0.5, bool $single = false): float
    {
        return Library::call('helstrom_success', $single, [
            ['n', $d, 'd'],
            ['r', $prior],
            ['C', $rho, 'rho'],
            ['C', $sigma, 'sigma'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_choi_from_kraus, or its _f32 form when `$single` is true. */
    public static function choiFromKraus(int $dIn, int $dOut, array $kraus, bool $single = false): array
    {
        return Library::call('choi_from_kraus', $single, [
            ['n', $dIn, 'd_in'],
            ['n', $dOut, 'd_out'],
            ['C', $kraus, 'kraus'],
            ['oC', self::sq(self::mul($dIn, $dOut)), 'd_in'],
        ])[0];
    }

    /** Call rm_diamond_choi_of_unitary, or its _f32 form when `$single` is true. */
    public static function choiOfUnitary(int $d, array $u, bool $single = false): array
    {
        return Library::call('choi_of_unitary', $single, [
            ['n', $d, 'd'],
            ['C', $u, 'u'],
            ['oC', self::sq(self::mul($d, $d)), 'd'],
        ])[0];
    }

    /** Call rm_diamond_choi_output_trace, or its _f32 form when `$single` is true. */
    public static function choiOutputTrace(int $dIn, int $dOut, array $j, bool $single = false): array
    {
        return Library::call('choi_output_trace', $single, [
            ['n', $dIn, 'd_in'],
            ['n', $dOut, 'd_out'],
            ['C', $j, 'j'],
            ['oC', self::mul($dIn, $dIn), 'd_in'],
        ])[0];
    }

    /** Call rm_diamond_diamond_bounds, or its _f32 form when `$single` is true. */
    public static function diamondBounds(int $dIn, int $dOut, array $j, bool $single = false): Bounds
    {
        return Library::call('diamond_bounds', $single, [
            ['n', $dIn, 'd_in'],
            ['n', $dOut, 'd_out'],
            ['C', $j, 'j'],
            ['oB'],
        ])[0];
    }

    /** Call rm_diamond_diamond_distance_bounds, or its _f32 form when `$single` is true. */
    public static function diamondDistanceBounds(int $dIn, int $dOut, array $j1, array $j2, bool $single = false): Bounds
    {
        return Library::call('diamond_distance_bounds', $single, [
            ['n', $dIn, 'd_in'],
            ['n', $dOut, 'd_out'],
            ['C', $j1, 'j1'],
            ['C', $j2, 'j2'],
            ['oB'],
        ])[0];
    }

    /** Call rm_diamond_diamond_lower_at, or its _f32 form when `$single` is true. */
    public static function diamondLowerAt(int $dIn, int $dOut, array $j, array $sigma, bool $single = false): float
    {
        return Library::call('diamond_lower_at', $single, [
            ['n', $dIn, 'd_in'],
            ['n', $dOut, 'd_out'],
            ['C', $j, 'j'],
            ['C', $sigma, 'sigma'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_diamond_lower_product, or its _f32 form when `$single` is true. */
    public static function diamondLowerProduct(int $dIn, int $dOut, array $j, array $ket, bool $single = false): float
    {
        return Library::call('diamond_lower_product', $single, [
            ['n', $dIn, 'd_in'],
            ['n', $dOut, 'd_out'],
            ['C', $j, 'j'],
            ['C', $ket, 'ket'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_pauli_twirl, or its _f32 form when `$single` is true. */
    public static function pauliTwirl(int $n, array $j, bool $single = false): array
    {
        return Library::call('pauli_twirl', $single, [
            ['n', $n, 'n'],
            ['C', $j, 'j'],
            ['oR', self::pow(4, $n), 'n'],
        ])[0];
    }

    /** Call rm_diamond_average_gate_fidelity, or its _f32 form when `$single` is true. */
    public static function averageGateFidelity(int $d, array $j, bool $single = false): float
    {
        return Library::call('average_gate_fidelity', $single, [
            ['n', $d, 'd'],
            ['C', $j, 'j'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_schatten_norm, or its _f32 form when `$single` is true. */
    public static function schattenNorm(int $d, array $a, float $p, bool $single = false): float
    {
        return Library::call('schatten_norm', $single, [
            ['n', $d, 'd'],
            ['C', $a, 'a'],
            ['r', $p],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_state_fidelity, or its _f32 form when `$single` is true. */
    public static function stateFidelity(int $d, array $rho, array $sigma, bool $single = false): float
    {
        return Library::call('state_fidelity', $single, [
            ['n', $d, 'd'],
            ['C', $rho, 'rho'],
            ['C', $sigma, 'sigma'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_weyl_channel_diamond, or its _f32 form when `$single` is true. */
    public static function weylChannelDiamond(int $d, array $p, array $q, bool $single = false): float
    {
        return Library::call('weyl_channel_diamond', $single, [
            ['n', $d, 'd'],
            ['R', $p],
            ['R', $q],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_dephasing_diamond, or its _f32 form when `$single` is true. */
    public static function dephasingDiamond(int $d, float $p, float $q, bool $single = false): float
    {
        return Library::call('dephasing_diamond', $single, [
            ['n', $d, 'd'],
            ['r', $p],
            ['r', $q],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_weyl_channel_choi, or its _f32 form when `$single` is true. */
    public static function weylChannelChoi(int $d, array $p, bool $single = false): array
    {
        return Library::call('weyl_channel_choi', $single, [
            ['n', $d, 'd'],
            ['R', $p],
            ['oC', self::sq(self::mul($d, $d)), 'd'],
        ])[0];
    }

    /** Call rm_diamond_pauli_transfer_matrix, or its _f32 form when `$single` is true. */
    public static function pauliTransferMatrix(int $n, array $j, bool $single = false): array
    {
        return Library::call('pauli_transfer_matrix', $single, [
            ['n', $n, 'n'],
            ['C', $j, 'j'],
            ['oR', self::pow(16, $n), 'n'],
        ])[0];
    }

    /** Call rm_diamond_process_fidelity, or its _f32 form when `$single` is true. */
    public static function processFidelity(int $d, array $j, bool $single = false): float
    {
        return Library::call('process_fidelity', $single, [
            ['n', $d, 'd'],
            ['C', $j, 'j'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_unitarity, or its _f32 form when `$single` is true. */
    public static function unitarity(int $n, array $j, bool $single = false): float
    {
        return Library::call('unitarity', $single, [
            ['n', $n, 'n'],
            ['C', $j, 'j'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_unitary_diamond_copies_from_phases, or its _f32 form when `$single` is true. */
    public static function unitaryDiamondCopiesFromPhases(array $phases, int $copies, bool $single = false): float
    {
        return Library::call('unitary_diamond_copies_from_phases', $single, [
            ['R', $phases],
            ['u', $copies, 'copies'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_unitary_discrimination_copies_from_phases, or its _f32 form when `$single` is true. */
    public static function unitaryDiscriminationCopiesFromPhases(array $phases, int $copies, float $prior = 0.5, bool $single = false): float
    {
        return Library::call('unitary_discrimination_copies_from_phases', $single, [
            ['r', $prior],
            ['R', $phases],
            ['u', $copies, 'copies'],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_copies_for_perfect_discrimination, or its _f32 form when `$single` is true. */
    public static function copiesForPerfectDiscrimination(array $phases, bool $single = false): int
    {
        return Library::call('copies_for_perfect_discrimination', $single, [
            ['R', $phases],
            ['oU'],
        ])[0];
    }

    /** Call rm_diamond_pauli_channel_discrimination, or its _f32 form when `$single` is true. */
    public static function pauliChannelDiscrimination(int $n, array $p, array $q, float $prior = 0.5, bool $single = false): float
    {
        return Library::call('pauli_channel_discrimination', $single, [
            ['r', $prior],
            ['n', $n, 'n'],
            ['R', $p],
            ['R', $q],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_depolarizing_discrimination, or its _f32 form when `$single` is true. */
    public static function depolarizingDiscrimination(int $d, float $p, float $q, float $prior = 0.5, bool $single = false): float
    {
        return Library::call('depolarizing_discrimination', $single, [
            ['r', $prior],
            ['n', $d, 'd'],
            ['r', $p],
            ['r', $q],
            ['oS'],
        ])[0];
    }

    /** Call rm_diamond_qubit_ptm_discrimination, or its _f32 form when `$single` is true. */
    public static function qubitPtmDiscrimination(array $a, array $b, float $prior = 0.5, bool $single = false): float
    {
        return Library::call('qubit_ptm_discrimination', $single, [
            ['r', $prior],
            ['R', $a],
            ['R', $b],
            ['oS'],
        ])[0];
    }
}
