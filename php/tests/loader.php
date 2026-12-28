<?php

declare(strict_types=1);

// The loader order: RICEMATH_DIAMOND_LIB, then php/lib, then the system search.
require __DIR__ . '/common.php';

/** Run the child program with an environment value and return its output. */
function child(?string $lib): string
{
    $env = getenv();
    unset($env['RICEMATH_DIAMOND_LIB'], $env['LD_LIBRARY_PATH']);
    if ($lib !== null) {
        $env['RICEMATH_DIAMOND_LIB'] = $lib;
    }
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', __DIR__ . '/loader_child.php'];
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    proc_close($proc);
    return $out . $err;
}

$good = getenv('RICEMATH_DIAMOND_LIB');
T::ok(is_string($good) && is_file($good), 'RICEMATH_DIAMOND_LIB is not set to a file for the test');
$out = child((string) $good);
T::ok(str_starts_with($out, 'VERSION '), "the library from RICEMATH_DIAMOND_LIB did not load: $out");

$out = child('/nonexistent/libricemath_diamond_capi.so');
T::ok(str_starts_with($out, 'ERROR LoadFailed'), "a bad path gives LoadFailed: $out");
$a = strpos($out, 'RICEMATH_DIAMOND_LIB');
$b = strpos($out, 'php/lib');
$c = strpos($out, 'system search');
T::ok($a !== false && $b !== false && $c !== false && $a < $b && $b < $c, "the error names the three places in order: $out");
T::ok(str_contains($out, '/nonexistent/libricemath_diamond_capi.so'), 'the error names the path');
T::finish('loader');
