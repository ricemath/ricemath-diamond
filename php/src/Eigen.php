<?php

declare(strict_types=1);

namespace RiceMath\Diamond;

/** The eigenvalues and eigenvectors of a Hermitian matrix. */
final readonly class Eigen
{
    /**
     * @param list<float> $values the eigenvalues, from the smallest to the largest
     * @param list<float> $vectors the eigenvectors as a row-major complex matrix, pairs re, im
     */
    public function __construct(public array $values, public array $vectors)
    {
    }
}
