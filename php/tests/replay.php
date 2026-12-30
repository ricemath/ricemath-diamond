<?php

declare(strict_types=1);

// Replays every row of the repository fixtures (the data of the Java ReplayTest) through the PHP
// calls, in double and in float form, with the same tolerances as the Java test.
require __DIR__ . '/common.php';

use RiceMath\Diamond\Diamond;
use RiceMath\Diamond\DiamondException;
use RiceMath\Diamond\ErrorKind;

/** @param list<float> $a */
function cut(array $a, int $from, int $to): array
{
    $from = min($from, count($a));
    $to = min($to, count($a));
    return array_slice($a, $from, max(0, $to - $from));
}

/**
 * Run one fixture function.
 *
 * @param list<int> $i
 * @param list<float> $a
 * @return list<float>
 */
function run(string $fn, array $i, array $a, bool $s): array
{
    $h = intdiv(count($a), 2);
    $big = 2 * ($i[0] ?? 0) * ($i[1] ?? 0) * ($i[0] ?? 0) * ($i[1] ?? 0);
    $k = 1 + 2 * ($i[0] ?? 0) * ($i[0] ?? 0);
    $bounds = static fn (object $b): array => [$b->lower, $b->upper];
    return match ($fn) {
        'hermitian_eigenvalues' => Diamond::hermitianEigenvalues($i[0], $a, $s),
        'hermitian_eigen' => Diamond::hermitianEigen($i[0], $a, $s)->values,
        'psd_sqrt' => Diamond::psdSqrt($i[0], $a, $s),
        'trace_norm' => [Diamond::traceNorm($i[0], $a, $s)],
        'operator_norm' => [Diamond::operatorNorm($i[0], $a, $s)],
        'helstrom_success' => [Diamond::helstromSuccess($i[0], cut($a, 1, $k), cut($a, $k, count($a)), $a[0], $s)],
        'choi_from_kraus' => Diamond::choiFromKraus($i[0], $i[1], $a, $s),
        'choi_of_unitary' => Diamond::choiOfUnitary($i[0], $a, $s),
        'choi_output_trace' => Diamond::choiOutputTrace($i[0], $i[1], $a, $s),
        'diamond_bounds' => $bounds(Diamond::diamondBounds($i[0], $i[1], $a, $s)),
        'diamond_distance_bounds' => $bounds(
            Diamond::diamondDistanceBounds($i[0], $i[1], cut($a, 0, $big), cut($a, $big, count($a)), $s)
        ),
        'diamond_lower_at' => [Diamond::diamondLowerAt($i[0], $i[1], cut($a, 0, $big), cut($a, $big, count($a)), $s)],
        'diamond_lower_product' => [
            Diamond::diamondLowerProduct($i[0], $i[1], cut($a, 0, $big), cut($a, $big, count($a)), $s),
        ],
        'unitary_discrimination_from_phases' => [
            Diamond::unitaryDiscriminationFromPhases(cut($a, 1, count($a)), $a[0], $s),
        ],
        'unitary_discrimination_qubit' => [
            Diamond::unitaryDiscriminationQubit(cut($a, 1, 9), cut($a, 9, count($a)), $a[0], $s),
        ],
        'unitary_diamond_from_phases' => [Diamond::unitaryDiamondFromPhases($a, $s)],
        'unitary_diamond_qubit' => [Diamond::unitaryDiamondQubit(cut($a, 0, 8), cut($a, 8, count($a)), $s)],
        'pauli_twirl' => Diamond::pauliTwirl($i[0], $a, $s),
        'average_gate_fidelity' => [Diamond::averageGateFidelity($i[0], $a, $s)],
        'pauli_diagonal_diamond' => [Diamond::pauliDiagonalDiamond($i[0], $a, $s)],
        'pauli_channel_diamond' => [Diamond::pauliChannelDiamond(
            $i[0],
            cut($a, 0, 1 << (2 * $i[0])),
            cut($a, 1 << (2 * $i[0]), count($a)),
            $s
        )],
        'qubit_ptm_diamond' => [Diamond::qubitPtmDiamond(cut($a, 0, $h), cut($a, $h, count($a)), $s)],
        'depolarizing_diamond' => [Diamond::depolarizingDiamond($i[0], $a[0], $a[1], $s)],
        default => throw new RuntimeException("no PHP call for fixture function $fn"),
    };
}

/** @return list<float> */
function numbers(string $field): array
{
    if ($field === '-') {
        return [];
    }
    return array_map(static function (string $t): float {
        return match (strtolower($t)) {
            'nan' => NAN,
            'inf', '+inf', 'infinity' => INF,
            '-inf', '-infinity' => -INF,
            default => (float) $t,
        };
    }, explode(';', $field));
}

/** @param list<float> $a @param list<float> $b */
function maxDiff(array $a, array $b): float
{
    if (count($a) !== count($b)) {
        return INF;
    }
    $m = 0.0;
    foreach ($a as $k => $v) {
        $d = abs($v - $b[$k]);
        if ($d > $m) {
            $m = $d;
        }
    }
    return $m;
}

function replay(string $dir, string $file, bool $single): void
{
    $lines = [];
    foreach (file("$dir/$file", FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line !== '' && $line[0] !== '#') {
            $lines[] = $line;
        }
    }
    $header = explode("\t", array_shift($lines));
    $col = array_flip($header);
    $eps = $single ? 2.0 ** -23 : 2.0 ** -52;
    $rows = 0;
    $errorRows = 0;
    foreach ($lines as $line) {
        $r = explode("\t", $line);
        $fn = $r[$col['function']];
        $at = "$file $fn {$r[$col['case']]} {$r[$col['args']]}";
        $want = $r[$col['error']];
        $args = numbers($r[$col['args']]);
        $ints = array_map('intval', numbers($r[$col['ints']]));
        $rows++;
        try {
            $y = run($fn, $ints, $args, $single);
            T::ok($want === '-', "$at: expected error $want, got a value");
            if ($want === '-') {
                $bound = (float) $r[$col['k']] * $eps * (float) $r[$col['scale']];
                $o = numbers($r[$col['o']]);
                T::ok(maxDiff($y, $o) <= $bound, "$at: route O error " . maxDiff($y, $o) . " bound $bound");
                if ($r[$col['x']] !== '-') {
                    $xs = numbers($r[$col['x']]);
                    T::ok(maxDiff($y, $xs) <= $bound + maxDiff($xs, $o), "$at: route X error");
                }
            }
        } catch (DiamondException $e) {
            $errorRows++;
            $fine = $want === 'NoValue' ? $e->kind === ErrorKind::NoValue
                : str_starts_with($want, 'InvalidInput:') && $e->kind === ErrorKind::InvalidInput
                    && $want === 'InvalidInput:' . $e->field;
            T::ok($fine, "$at: expected $want, got " . $e->getMessage());
        }
    }
    T::ok($rows > 300, "$file: too few rows: $rows");
    echo "$file: $rows rows, $errorRows error rows\n";
}

$dir = getenv('RICEMATH_FIXTURES') ?: __DIR__ . '/../../tests/fixtures';
replay($dir, 'values.tsv', false);
replay($dir, 'values_f32.tsv', true);

// Functions with no replay data in the fixtures are named here with the reason; this is no failure.
$covered = ['hermitian_eigenvalues', 'hermitian_eigen', 'psd_sqrt', 'trace_norm', 'operator_norm',
    'helstrom_success', 'choi_from_kraus', 'choi_of_unitary', 'choi_output_trace', 'diamond_bounds',
    'diamond_distance_bounds', 'diamond_lower_at', 'diamond_lower_product',
    'unitary_discrimination_from_phases', 'unitary_discrimination_qubit', 'unitary_diamond_from_phases',
    'unitary_diamond_qubit', 'pauli_twirl', 'average_gate_fidelity', 'pauli_diagonal_diamond',
    'pauli_channel_diamond', 'qubit_ptm_diamond', 'depolarizing_diamond'];
$header = (string) file_get_contents(__DIR__ . '/../../capi/include/ricemath_diamond.h');
preg_match_all('/rm_diamond_(\w+)\(/', $header, $m);
$noData = [];
foreach (array_unique($m[1]) as $name) {
    $base = preg_replace('/_f32$/', '', $name);
    if (!in_array($base, $covered, true) && !str_starts_with($base, 'error_kind') && $base !== 'version') {
        $noData[$base] = true;
    }
}
foreach (array_keys($noData) as $name) {
    echo "NO REPLAY DATA: $name: the fixtures of tests/fixtures have no row for this function\n";
}
T::finish('replay');
