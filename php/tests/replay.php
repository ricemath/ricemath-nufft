<?php

declare(strict_types=1);

// Replays the rows of tests/fixtures/values.tsv, as the Java ReplayTest does, with the same
// tolerances, in double and in float where the Java test has both.

require __DIR__ . '/common.php';

use RiceMath\Nufft\ModeOrder;
use RiceMath\Nufft\Nufft;
use RiceMath\Nufft\Sign;

/** @return list<float> */
function nums(string $text): array
{
    return $text === '' ? [] : array_map('floatval', explode(',', $text));
}

function sign_of(string $text): Sign
{
    return $text === '1' ? Sign::Plus : Sign::Minus;
}

/** @return list<array{args: list<string>, value: list<float>, scale: float}> */
function rows(string $function): array
{
    $path = getenv('RICEMATH_NUFFT_FIXTURES') ?: repo_root() . '/tests/fixtures/values.tsv';
    $out = [];
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (str_starts_with($line, '#') || str_starts_with($line, "function\t")) {
            continue;
        }
        $f = explode("\t", $line);
        if ($f[0] === $function) {
            $out[] = ['args' => explode(';', $f[1]), 'value' => nums($f[3]), 'scale' => ($f[4] ?? '') === '' ? 1.0 : (float) $f[4]];
        }
    }
    check($out !== [], "no fixture rows for $function");
    return $out;
}

/** @var array<string, true> $covered */
$covered = [];
$count = 0;

foreach ([false, true] as $single) {
    $eps = $single ? 1e-5 : 1e-12;
    $tag = $single ? 'f32' : 'f64';
    foreach (rows('type1_1d') as $r) {
        $got = Nufft::nufft1(nums($r['args'][2]), nums($r['args'][3]), (int) $r['args'][1], sign_of($r['args'][0]), $eps, $single);
        close($got, $r['value'], 10 * $eps * $r['scale'], "type1_1d $tag");
        $covered['nufft1' . $tag] = true;
        $count++;
    }
    foreach (rows('type2_1d') as $r) {
        $got = Nufft::nufft2(nums($r['args'][2]), nums($r['args'][3]), sign_of($r['args'][0]), $eps, $single);
        close($got, $r['value'], 10 * $eps * $r['scale'], "type2_1d $tag");
        $covered['nufft2' . $tag] = true;
        $count++;
    }
    foreach ([2, 3] as $d) {
        foreach ([1, 2] as $type) {
            foreach (rows("type{$type}_{$d}d") as $r) {
                $shape = array_map('intval', explode(',', $r['args'][1]));
                $p = nums($r['args'][2]);
                $c = nums($r['args'][3]);
                $s = sign_of($r['args'][0]);
                $got = match ([$type, $d]) {
                    [1, 2] => Nufft::nufft12d($p, $c, $shape, $s, $eps, $single),
                    [1, 3] => Nufft::nufft13d($p, $c, $shape, $s, $eps, $single),
                    [2, 2] => Nufft::nufft22d($p, $c, $shape, $s, $eps, $single),
                    default => Nufft::nufft23d($p, $c, $shape, $s, $eps, $single),
                };
                close($got, $r['value'], 10 * $eps * $r['scale'], "type{$type}_{$d}d $tag");
                $covered["nufft{$type}{$d}d$tag"] = true;
                $count++;
            }
        }
    }
    foreach ([1, 2, 3] as $d) {
        foreach (rows("type3_{$d}d") as $r) {
            $t = nums($r['args'][1]);
            $p = nums($r['args'][2]);
            $c = nums($r['args'][3]);
            $s = sign_of($r['args'][0]);
            $got = match ($d) {
                1 => Nufft::nufft31d($p, $c, $t, $s, $eps, $single),
                2 => Nufft::nufft32d($p, $c, $t, $s, $eps, $single),
                default => Nufft::nufft33d($p, $c, $t, $s, $eps, $single),
            };
            close($got, $r['value'], 10 * $eps * $r['scale'], "type3_{$d}d $tag");
            $covered["nufft3{$d}d$tag"] = true;
            $count++;
        }
    }
}

foreach (rows('type1_1d') as $r) {
    $got = Nufft::nudft1Direct(nums($r['args'][2]), nums($r['args'][3]), (int) $r['args'][1], sign_of($r['args'][0]));
    close($got, $r['value'], 10 * 1e-9 * $r['scale'], 'nudft1Direct');
    $covered['nudft1Directf64'] = true;
    $count++;
}
foreach (rows('type2_1d') as $r) {
    $got = Nufft::nudft2Direct(nums($r['args'][2]), nums($r['args'][3]), sign_of($r['args'][0]));
    close($got, $r['value'], 10 * 1e-9 * $r['scale'], 'nudft2Direct');
    $covered['nudft2Directf64'] = true;
    $count++;
}
foreach (rows('polar') as $r) {
    $a = array_map('floatval', array_slice($r['args'], 0, 5));
    $pv = Nufft::polar(...$a);
    $got = [$pv->amplitude, $pv->amplitudeStdDev, $pv->phase, $pv->phaseStdDev];
    foreach ($got as $i => $g) {
        check(abs($g - $r['value'][$i]) <= 1e-14 * (1 + abs($r['value'][$i])), "polar item $i: $g vs {$r['value'][$i]}");
    }
    $covered['polarf64'] = true;
    $count++;
}
foreach (rows('type1_1d_u') as $r) {
    $n = (int) $r['args'][0];
    $res = Nufft::nufft1U(nums($r['args'][1]), nums($r['args'][2]), nums($r['args'][3]), nums($r['args'][4]), $n, Sign::Plus, 1e-12);
    check(count($res->values) === 2 * $n, 'values length ' . count($res->values));
    close($res->variances, $r['value'], 10 * 1e-12 * $r['scale'], 'type1_1d_u');
    $covered['nufft1Uf64'] = true;
    $count++;
}

// A batch of two equal vectors gives two copies of the single result.
$r = rows('type1_1d')[0];
$p = nums($r['args'][2]);
$c = nums($r['args'][3]);
$n = (int) $r['args'][1];
$batch = Nufft::nufft1Batch($p, array_merge($c, $c), $n, 2, Sign::Minus, 1e-12, ModeOrder::Rising);
$single = Nufft::nufft1($p, $c, $n, Sign::Minus, 1e-12);
$tol = 100 * 1e-12 * $r['scale'];
close(array_slice($batch, 0, count($single)), $single, $tol, 'batch vector 0');
close(array_slice($batch, count($single)), $single, $tol, 'batch vector 1');
$covered['nufft1Batchf64'] = true;

// Name each function that has no replay data, with the reason. It is not a failure.
$methods = array_map(
    static fn (ReflectionMethod $m): string => $m->getName(),
    array_filter(
        (new ReflectionClass(Nufft::class))->getMethods(ReflectionMethod::IS_PUBLIC),
        static fn (ReflectionMethod $m): bool => $m->isStatic(),
    ),
);
$none = [];
foreach ($methods as $name) {
    if (!isset($covered[$name . 'f64']) && !isset($covered[$name . 'f32'])) {
        $none[] = $name;
    }
}
echo 'no replay data (no rows for this function in tests/fixtures/values.tsv, as in the Java replay): ', implode(', ', $none), "\n";
echo "replay ok: $count fixture rows\n";
