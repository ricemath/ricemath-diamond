<?php

declare(strict_types=1);

// Autoloader for use without Composer: require this file once.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Diamond\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
    }
});
