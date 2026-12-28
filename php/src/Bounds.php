<?php

declare(strict_types=1);

namespace RiceMath\Diamond;

/** A lower and an upper bound of a number. */
final readonly class Bounds
{
    public function __construct(public float $lower, public float $upper)
    {
    }
}
