<?php

declare(strict_types=1);

namespace RiceMath\Nufft;

/** Thrown when an input is bad or the C library does not load. */
final class NufftException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
        public readonly int $expected = 0,
        public readonly int $found = 0,
    ) {
        $text = $kind->name . ($argument === '' ? '' : ' ' . $argument) . ': ' . $reason;
        parent::__construct($text);
    }
}
