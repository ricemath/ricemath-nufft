<?php

declare(strict_types=1);

namespace RiceMath\Nufft;

/** An amplitude and a phase, each with a standard deviation. The phase is in radians. */
final readonly class PolarValue
{
    public function __construct(
        public float $amplitude,
        public float $amplitudeStdDev,
        public float $phase,
        public float $phaseStdDev,
    ) {
    }
}
