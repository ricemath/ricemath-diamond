<?php

declare(strict_types=1);

// Every function of the C headers needs a call in the wrapper or a line in php/not-in-this-package.tsv.
require __DIR__ . '/common.php';

/**
 * Return the names of the C functions that have no call and no reason line.
 *
 * @param list<string> $names
 * @param list<string> $reasons
 * @return list<string>
 */
function missing(array $names, string $wrapper, array $reasons): array
{
    $code = '';
    foreach (token_get_all($wrapper) as $token) {
        if (is_array($token) && !in_array($token[0], [T_COMMENT, T_DOC_COMMENT], true)) {
            $code .= $token[1];
        } elseif (is_string($token)) {
            $code .= $token;
        }
    }
    $out = [];
    foreach ($names as $name) {
        $base = preg_replace('/_f32$/', '', $name);
        $short = substr($base, strlen('rm_diamond_'));
        $called = str_contains($code, "Library::call('$short'") || str_contains($code, "->$base(");
        $single = $base === $name || str_contains($code, '$single');
        if (!(($called && $single) || in_array($name, $reasons, true))) {
            $out[] = $name;
        }
    }
    return $out;
}

/** @return list<string> */
function headerNames(string $dir): array
{
    $names = [];
    foreach (glob("$dir/*.h") ?: [] as $file) {
        preg_match_all('/\b(rm_diamond_\w+)\s*\(/', (string) file_get_contents($file), $m);
        array_push($names, ...$m[1]);
    }
    return array_values(array_unique($names));
}

$root = dirname(__DIR__, 2);
$names = headerNames("$root/capi/include");
T::ok(count($names) > 0, 'the headers have no function names');
$wrapper = '';
foreach (glob("$root/php/src/*.php") ?: [] as $file) {
    $wrapper .= file_get_contents($file);
}
$reasons = [];
foreach (file("$root/php/not-in-this-package.tsv", FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $cols = explode("\t", $line);
    T::ok(count($cols) === 2 && $cols[1] !== '', "bad line in not-in-this-package.tsv: $line");
    $reasons[] = $cols[0];
}
$lost = missing($names, $wrapper, $reasons);
T::ok($lost === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $lost));
foreach ($reasons as $r) {
    T::ok(in_array($r, $names, true), "not-in-this-package.tsv names a function that is not in the headers: $r");
}
// The check itself: a function with no call and no line is found and named.
$found = missing([...$names, 'rm_diamond_bulk_made_up'], $wrapper, $reasons);
T::ok($found === ['rm_diamond_bulk_made_up'], 'the coverage check does not name a missing function');
echo count($names) . " C names read from the headers\n";
T::finish('coverage');
