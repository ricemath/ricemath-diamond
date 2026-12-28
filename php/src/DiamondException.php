<?php

declare(strict_types=1);

namespace RiceMath\Diamond;

/** The exception that a call throws when the C library rejects the input or cannot be loaded. */
final class DiamondException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $status = 0,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $text = $kind->name . ($field !== '' ? " $field" : '') . ($reason !== '' ? ": $reason" : '');
        parent::__construct($text, $status);
    }
}
