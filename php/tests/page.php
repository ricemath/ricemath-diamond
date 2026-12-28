<?php

declare(strict_types=1);

// The page php/README.md: no "in preparation" line, no false claims, a table line for each function.
require __DIR__ . '/common.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents("$root/php/README.md");
T::ok(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $bad) {
    T::ok(!str_contains($page, $bad) || str_contains($page, "not on $bad"), "the page names $bad");
}
foreach (['## Install', '## How to read an error', '## How to read a result with a standard deviation',
    '## Table of functions', '## Release notes'] as $head) {
    T::ok(str_contains($page, "\n$head\n"), "the page has no heading $head");
}
T::ok(str_contains($page, 'ffi.enable') && str_contains($page, 'preload'), 'the page does not explain ffi.enable and preloading');

$table = '';
if (preg_match('/## Table of functions(.*?)\n## /s', $page, $m)) {
    $table = $m[1];
}
$notIn = (string) file_get_contents("$root/php/not-in-this-package.tsv");
$count = 0;
foreach (glob("$root/capi/include/*.h") ?: [] as $file) {
    preg_match_all('/\b(rm_diamond_\w+)\s*\(/', (string) file_get_contents($file), $m);
    foreach (array_unique($m[1]) as $name) {
        $base = preg_replace('/_f32$/', '', $name);
        if ($base !== $name) {
            continue;
        }
        $short = substr($base, strlen('rm_diamond_'));
        $camel = lcfirst(str_replace('_', '', ucwords($short, '_')));
        $count++;
        if (str_contains($notIn, "$base\t")) {
            T::ok(str_contains($page, $base), "the page does not name the omitted function $base");
        } elseif ($short === 'version') {
            T::ok(str_contains($page, 'Diamond::version'), 'the page does not name version');
        } else {
            T::ok(str_contains($table, "`$camel`"), "the table has no line for $camel");
        }
    }
}
T::ok($count > 0, 'no function names in the headers');
T::ok(preg_match('/```php\n.*?```\n\n```text\n/s', $page) === 1, 'the page has no example with an output block');
T::finish('page');
