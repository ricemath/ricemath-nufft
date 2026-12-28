<?php

declare(strict_types=1);

namespace RiceMath\Nufft;

/** The order of the modes in a batch result. */
enum ModeOrder: int
{
    /** From the most negative mode up. */
    case Rising = 0;
    /** Mode 0 first, the negative modes last. */
    case Fft = 1;
}
