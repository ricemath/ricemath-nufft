<?php

declare(strict_types=1);

namespace RiceMath\Nufft;

/** A result with its variances. */
final readonly class WithVariance
{
    /**
     * @param list<float> $values    complex values as pairs (re, im)
     * @param list<float> $variances triples (variance of re, variance of im, covariance)
     */
    public function __construct(public array $values, public array $variances)
    {
    }
}
