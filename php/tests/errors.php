<?php

declare(strict_types=1);

// Errors: kind, field, reason and status of the exception, and no PHP message at all.
require __DIR__ . '/common.php';

use RiceMath\Diamond\Diamond;
use RiceMath\Diamond\DiamondException;
use RiceMath\Diamond\ErrorKind;

function caught(callable $f): ?DiamondException
{
    try {
        $f();
    } catch (DiamondException $e) {
        return $e;
    }
    return null;
}

$e = caught(static fn () => Diamond::traceNorm(17, [0.0, 0.0]));
T::ok($e !== null && $e->kind === ErrorKind::InvalidInput, 'd = 17 gives InvalidInput');
T::ok($e !== null && $e->field === 'd', 'the field is d');
T::ok($e !== null && $e->reason !== '', 'the reason is not empty');
T::ok($e !== null && $e->status === ErrorKind::InvalidInput->value + 256 * 1, 'the status code names position 0 + 1');
T::ok($e !== null && str_contains($e->getMessage(), 'InvalidInput d'), 'the message has kind and field');

$e = caught(static fn () => Diamond::traceNorm(2, [1.0, 0.0, 0.0], true));
T::ok($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'a', 'an odd complex list is refused');

$e = caught(static fn () => Diamond::traceNorm(-1, []));
T::ok($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'd', 'a negative size is refused');

$e = caught(static fn () => Diamond::traceNorm(2, [1.0, 0.0]));
T::ok($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'a', 'a short matrix names a');

$e = caught(static fn () => Diamond::pauliTwirl(40, []));
T::ok($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'n', 'a huge n is refused in PHP');

$e = caught(static fn () => Diamond::unitaryDiamondCopiesFromPhases([0.0, 1.0], -1));
T::ok($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'copies', 'copies below 0 is refused');

// The process goes on after an error, and a good call still works.
T::ok(abs(Diamond::traceNorm(2, [3.0, 0, 0, 0, 0, 0, -4.0, 0]) - 7.0) < 1e-12, 'a call works after an error');
T::ok(abs(Diamond::traceNorm(2, [3.0, 0, 0, 0, 0, 0, -4.0, 0], true) - 7.0) < 1e-6, 'the float form works');
T::ok(Diamond::copiesForPerfectDiscrimination([0.0, 1.0]) === 4, 'copies is an int');
T::ok(Diamond::version() !== '', 'version is not empty');
// Any PHP message (notice, deprecation) would have stopped this program with exit code 1.
T::finish('errors');
