<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Each test exits with code 1 on a failure.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new ErrorException($text, 0, $no, $file, $line);
});

require __DIR__ . '/../src/autoload.php';

/** Print a failure and stop with exit code 1. */
function fail(string $text): never
{
    fwrite(STDERR, "FAILED: $text\n");
    exit(1);
}

/** Fail when the condition is false. */
function check(bool $condition, string $text): void
{
    if (!$condition) {
        fail($text);
    }
}

/** The root folder of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/**
 * Fail when two lists differ by more than the tolerance in any item.
 *
 * @param list<float> $got
 * @param list<float> $expected
 */
function close(array $got, array $expected, float $tolerance, string $what): void
{
    check(count($got) === count($expected), "$what: length " . count($got) . ' instead of ' . count($expected));
    foreach ($got as $i => $g) {
        if (!(abs($g - $expected[$i]) <= $tolerance)) {
            fail("$what: item $i is $g, expected {$expected[$i]} within $tolerance");
        }
    }
}
