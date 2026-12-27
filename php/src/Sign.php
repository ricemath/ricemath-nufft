<?php

declare(strict_types=1);

namespace RiceMath\Nufft;

/** The sign of the exponent in the kernel. */
enum Sign: int
{
    case Minus = 0;
    case Plus = 1;
}
