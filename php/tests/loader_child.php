<?php

declare(strict_types=1);

// Child program of loader.php: loads the library and prints the version, or the exception text.
require __DIR__ . '/common.php';

use RiceMath\Diamond\Diamond;
use RiceMath\Diamond\DiamondException;

try {
    $version = Diamond::version();
    echo "VERSION $version\n";
} catch (DiamondException $e) {
    echo 'ERROR ', $e->kind->name, ' ', $e->getMessage(), "\n";
}
