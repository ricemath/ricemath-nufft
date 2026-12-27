<?php

declare(strict_types=1);

// A bad input throws NufftException with the fields of the C error detail.

require __DIR__ . '/common.php';

use RiceMath\Nufft\ErrorKind;
use RiceMath\Nufft\ModeOrder;
use RiceMath\Nufft\Nufft;
use RiceMath\Nufft\NufftException;
use RiceMath\Nufft\Sign;

/** Run the call and return the exception, or fail when there is none. */
function thrown(callable $call, string $what): NufftException
{
    try {
        $call();
    } catch (NufftException $e) {
        return $e;
    }
    fail("$what: no exception");
}

$e = thrown(static fn () => Nufft::nufft1([0.0], [1.0, 0.0], 3, Sign::Plus, 5.0), 'eps too large');
check($e->kind === ErrorKind::InvalidInput, 'eps kind ' . $e->kind->name);
check($e->argument === 'eps', 'eps argument ' . $e->argument);
check($e->reason !== '', 'eps reason is empty');

$e = thrown(static fn () => Nufft::nufft1([0.0, 1.0], [1.0, 0.0], 3, Sign::Plus, 1e-6), 'strengths too short');
check($e->kind === ErrorKind::Length, 'length kind ' . $e->kind->name);
check($e->expected !== $e->found, 'length: expected and found are equal');

$e = thrown(static fn () => Nufft::nufft1([0.0], [1.0], 3, Sign::Plus, 1e-6), 'odd complex array');
check($e->kind === ErrorKind::Length && $e->argument === 'strengths', 'odd complex array: ' . $e->getMessage());

$e = thrown(static fn () => Nufft::nufft12d([0.0, 0.0, 1.0], [1.0, 0.0], [4, 4], Sign::Plus, 1e-6), 'odd point rows');
check($e->kind === ErrorKind::Length && $e->argument === 'points', 'odd point rows: ' . $e->getMessage());

$e = thrown(static fn () => Nufft::nufft12d([0.0, 0.0], [1.0, 0.0], [4], Sign::Plus, 1e-6), 'short shape');
check($e->kind === ErrorKind::Length && $e->argument === 'shape', 'short shape: ' . $e->getMessage());

$e = thrown(static fn () => Nufft::nufft1Batch([0.0], [1.0, 0.0], 3, 0, Sign::Plus, 1e-6, ModeOrder::Fft), 'count zero');
check($e->kind === ErrorKind::InvalidInput && $e->argument === 'count', 'count zero: ' . $e->getMessage());

$e = thrown(static fn () => Nufft::nufft2Batch([0.0], [1.0, 0.0, 2.0, 0.0, 3.0, 0.0], 2, Sign::Plus, 1e-6, ModeOrder::Fft), 'modes not divisible');
check($e->kind === ErrorKind::Length, 'modes not divisible: ' . $e->getMessage());

$e = thrown(static fn () => Nufft::nufft1([0.0], [1.0, 0.0], 3, Sign::Plus, 1e-12, true), 'float eps too small');
check($e->kind === ErrorKind::InvalidInput, 'float eps kind ' . $e->kind->name);

$e = thrown(static fn () => Nufft::nufft1([NAN], [1.0, 0.0], 3, Sign::Plus, 1e-6), 'point not finite');
check($e->kind === ErrorKind::InvalidInput, 'not finite kind ' . $e->kind->name);

// A good call after a bad one still works: the error does not stop the process.
$ok = Nufft::nufft1([0.0], [1.0, 0.0], 3, Sign::Plus, 1e-6);
check(count($ok) === 6, 'result length after an error');

echo "errors ok\n";
