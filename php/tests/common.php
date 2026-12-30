<?php

declare(strict_types=1);

// Shared helpers of the test programs: autoload, check counter, exit code.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $msg at $file:$line\n");
    exit(1);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Diamond\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

final class T
{
    public static int $checks = 0;
    public static int $failures = 0;

    public static function ok(bool $cond, string $what): void
    {
        self::$checks++;
        if (!$cond) {
            self::$failures++;
            fwrite(STDERR, "FAIL: $what\n");
        }
    }

    public static function finish(string $name): never
    {
        echo $name . ': ' . self::$checks . ' checks, ' . self::$failures . " failures\n";
        exit(self::$failures === 0 && self::$checks > 0 ? 0 : 1);
    }
}
