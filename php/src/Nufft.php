<?php

declare(strict_types=1);

namespace RiceMath\Nufft;

/**
 * Non-uniform fast Fourier transforms over the C library.
 *
 * A complex array is a flat list of pairs (re, im). A variance array is a flat list of triples.
 * A point array for two or three dimensions is a flat list of rows. The last argument of each
 * method, `$single`, selects the `float` (single precision) form of the C function.
 */
final class Nufft
{
    private const NAME_RE = '/^rm_nufft_(nudft|nufft)([123])(_direct)?(?:_([123])d)?(_batch)?(_u)?$/';

    /** @var array<string, list<array{string, string}>> */
    private static array $signatures = [];

    private function __construct()
    {
    }

    // ---- direct sums ----

    /** @param list<float> $points @param list<float> $strengths @return list<float> */
    public static function nudft1Direct(array $points, array $strengths, int $nModes, Sign $sign, bool $single = false): array
    {
        return self::go('rm_nufft_nudft1_direct', $single, compact('points', 'strengths', 'nModes', 'sign'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints */
    public static function nudft1DirectU(array $points, array $strengths, array $stdStrengths, array $stdPoints, int $nModes, Sign $sign, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nudft1_direct_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'nModes', 'sign'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $modes @return list<float> */
    public static function nudft2Direct(array $points, array $modes, Sign $sign, bool $single = false): array
    {
        return self::go('rm_nufft_nudft2_direct', $single, compact('points', 'modes', 'sign'))[0];
    }

    // ---- one dimension ----

    /** @param list<float> $points @param list<float> $strengths @return list<float> */
    public static function nufft1(array $points, array $strengths, int $nModes, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft1', $single, compact('points', 'strengths', 'nModes', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $modes @return list<float> */
    public static function nufft2(array $points, array $modes, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft2', $single, compact('points', 'modes', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints */
    public static function nufft1U(array $points, array $strengths, array $stdStrengths, array $stdPoints, int $nModes, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft1_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'nModes', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $modes @param list<float> $stdStrengths @param list<float> $stdPoints */
    public static function nufft2U(array $points, array $modes, array $stdStrengths, array $stdPoints, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft2_u', $single, compact('points', 'modes', 'stdStrengths', 'stdPoints', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    /** The number of complex scratch cells for n modes. */
    public static function scratchLen(int $n, float $eps, bool $single = false): int
    {
        return self::scratchCall('rm_nufft_scratch_len', $single, [self::size($n)], $eps);
    }

    /** Turns a complex value and its variance into an amplitude and a phase. */
    public static function polar(float $re, float $im, float $varRe, float $varIm, float $covariance, bool $single = false): PolarValue
    {
        $name = $single ? 'rm_nufft_polar_f32' : 'rm_nufft_polar';
        $suffix = $single ? '_f32' : '';
        $ffi = Library::ffi();
        $value = $ffi->new('rm_nufft_complex' . $suffix);
        $value->re = $re;
        $value->im = $im;
        $variance = $ffi->new('rm_nufft_complex_variance' . $suffix);
        $variance->re = $varRe;
        $variance->im = $varIm;
        $variance->covariance = $covariance;
        $out = $ffi->new('rm_nufft_polar_value' . $suffix . '[1]');
        $err = $ffi->new('rm_nufft_error[1]');
        self::check($ffi->$name($value, $variance, $out, $err), $err);
        $p = $out[0];
        return new PolarValue($p->amplitude, $p->amplitude_std_dev, $p->phase, $p->phase_std_dev);
    }

    // ---- two and three dimensions ----

    /** @param list<int> $shape */
    public static function gridScratchLen2d(array $shape, float $eps, bool $single = false): int
    {
        return self::scratchCall('rm_nufft_grid_scratch_len_2d', $single, self::shapeArg($shape, 2), $eps);
    }

    /** @param list<int> $shape */
    public static function gridScratchLen3d(array $shape, float $eps, bool $single = false): int
    {
        return self::scratchCall('rm_nufft_grid_scratch_len_3d', $single, self::shapeArg($shape, 3), $eps);
    }

    /** @param list<float> $points @param list<float> $strengths @param list<int> $shape @return list<float> */
    public static function nufft12d(array $points, array $strengths, array $shape, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft1_2d', $single, compact('points', 'strengths', 'shape', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<int> $shape @return list<float> */
    public static function nufft13d(array $points, array $strengths, array $shape, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft1_3d', $single, compact('points', 'strengths', 'shape', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $modes @param list<int> $shape @return list<float> */
    public static function nufft22d(array $points, array $modes, array $shape, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft2_2d', $single, compact('points', 'modes', 'shape', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $modes @param list<int> $shape @return list<float> */
    public static function nufft23d(array $points, array $modes, array $shape, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft2_3d', $single, compact('points', 'modes', 'shape', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints @param list<int> $shape */
    public static function nufft12dU(array $points, array $strengths, array $stdStrengths, array $stdPoints, array $shape, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft1_2d_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'shape', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints @param list<int> $shape */
    public static function nufft13dU(array $points, array $strengths, array $stdStrengths, array $stdPoints, array $shape, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft1_3d_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'shape', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $modes @param list<float> $stdStrengths @param list<float> $stdPoints @param list<int> $shape */
    public static function nufft22dU(array $points, array $modes, array $stdStrengths, array $stdPoints, array $shape, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft2_2d_u', $single, compact('points', 'modes', 'stdStrengths', 'stdPoints', 'shape', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $modes @param list<float> $stdStrengths @param list<float> $stdPoints @param list<int> $shape */
    public static function nufft23dU(array $points, array $modes, array $stdStrengths, array $stdPoints, array $shape, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft2_3d_u', $single, compact('points', 'modes', 'stdStrengths', 'stdPoints', 'shape', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    // ---- type 3 ----

    /** @param list<float> $points @param list<float> $targets */
    public static function nufft3ScratchLen1d(array $points, array $targets, float $eps, bool $single = false): int
    {
        return self::scratchCall('rm_nufft_nufft3_scratch_len_1d', $single, self::t3Args($points, $targets, 1), $eps);
    }

    /** @param list<float> $points @param list<float> $targets */
    public static function nufft3ScratchLen2d(array $points, array $targets, float $eps, bool $single = false): int
    {
        return self::scratchCall('rm_nufft_nufft3_scratch_len_2d', $single, self::t3Args($points, $targets, 2), $eps);
    }

    /** @param list<float> $points @param list<float> $targets */
    public static function nufft3ScratchLen3d(array $points, array $targets, float $eps, bool $single = false): int
    {
        return self::scratchCall('rm_nufft_nufft3_scratch_len_3d', $single, self::t3Args($points, $targets, 3), $eps);
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $targets @return list<float> */
    public static function nufft31d(array $points, array $strengths, array $targets, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft3_1d', $single, compact('points', 'strengths', 'targets', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $targets @return list<float> */
    public static function nufft32d(array $points, array $strengths, array $targets, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft3_2d', $single, compact('points', 'strengths', 'targets', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $targets @return list<float> */
    public static function nufft33d(array $points, array $strengths, array $targets, Sign $sign, float $eps, bool $single = false): array
    {
        return self::go('rm_nufft_nufft3_3d', $single, compact('points', 'strengths', 'targets', 'sign', 'eps'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints @param list<float> $targets */
    public static function nufft31dU(array $points, array $strengths, array $stdStrengths, array $stdPoints, array $targets, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft3_1d_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'targets', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints @param list<float> $targets */
    public static function nufft32dU(array $points, array $strengths, array $stdStrengths, array $stdPoints, array $targets, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft3_2d_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'targets', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints @param list<float> $targets */
    public static function nufft33dU(array $points, array $strengths, array $stdStrengths, array $stdPoints, array $targets, Sign $sign, float $eps, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft3_3d_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'targets', 'sign', 'eps'));
        return new WithVariance($r[0], $r[1]);
    }

    // ---- batches ----

    /** @param list<float> $points @param list<float> $strengths @return list<float> */
    public static function nufft1Batch(array $points, array $strengths, int $nModes, int $count, Sign $sign, float $eps, ModeOrder $modeOrder, bool $single = false): array
    {
        return self::go('rm_nufft_nufft1_batch', $single, compact('points', 'strengths', 'nModes', 'count', 'sign', 'eps', 'modeOrder'))[0];
    }

    /** @param list<float> $points @param list<float> $modes @return list<float> */
    public static function nufft2Batch(array $points, array $modes, int $count, Sign $sign, float $eps, ModeOrder $modeOrder, bool $single = false): array
    {
        return self::go('rm_nufft_nufft2_batch', $single, compact('points', 'modes', 'count', 'sign', 'eps', 'modeOrder'))[0];
    }

    /** @param list<float> $points @param list<float> $strengths @param list<float> $stdStrengths @param list<float> $stdPoints */
    public static function nufft1BatchU(array $points, array $strengths, array $stdStrengths, array $stdPoints, int $nModes, int $count, Sign $sign, float $eps, ModeOrder $modeOrder, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft1_batch_u', $single, compact('points', 'strengths', 'stdStrengths', 'stdPoints', 'nModes', 'count', 'sign', 'eps', 'modeOrder'));
        return new WithVariance($r[0], $r[1]);
    }

    /** @param list<float> $points @param list<float> $modes @param list<float> $stdStrengths @param list<float> $stdPoints */
    public static function nufft2BatchU(array $points, array $modes, array $stdStrengths, array $stdPoints, int $count, Sign $sign, float $eps, ModeOrder $modeOrder, bool $single = false): WithVariance
    {
        $r = self::go('rm_nufft_nufft2_batch_u', $single, compact('points', 'modes', 'stdStrengths', 'stdPoints', 'count', 'sign', 'eps', 'modeOrder'));
        return new WithVariance($r[0], $r[1]);
    }

    // ---- engine ----

    /**
     * The scratch size of one call.
     *
     * @param list<array{string, mixed}> $args the C arguments before eps, as type and value
     */
    private static function scratchCall(string $base, bool $single, array $args, float $eps): int
    {
        $name = $single ? $base . '_f32' : $base;
        $ffi = Library::ffi();
        $len = $ffi->new('size_t[1]');
        $err = $ffi->new('rm_nufft_error[1]');
        $keep = [];
        $call = [];
        foreach ($args as $arg) {
            [$type, $value] = $arg;
            if ($type === 'size') {
                $call[] = $value;
                continue;
            }
            $buf = self::buffer($ffi, $single ? 'float' : 'double', $value, $type === 'shape');
            $keep[] = $buf;
            $call[] = $buf;
            if ($type === 'rows') {
                $call[] = self::rows($value, $arg[2], 'points');
            }
        }
        $call[] = $eps;
        $call[] = $len;
        $call[] = $err;
        self::check($ffi->$name(...$call), $err);
        return (int) $len[0];
    }

    /** @return list<array{string, mixed}> */
    private static function shapeArg(array $shape, int $dim): array
    {
        if (count($shape) !== $dim) {
            throw new NufftException(ErrorKind::Length, 'shape', 'must have one item for each axis', $dim, count($shape));
        }
        return [['shape', $shape]];
    }

    private static function size(int $n): array
    {
        return ['size', $n];
    }

    /** @return list<array{string, mixed}> */
    private static function t3Args(array $points, array $targets, int $dim): array
    {
        return [['rows', $points, $dim], ['rows', $targets, $dim]];
    }

    private static function buffer(\FFI $ffi, string $type, array $values, bool $isSize = false): \FFI\CData
    {
        $n = count($values);
        $buf = $ffi->new(($isSize ? 'size_t' : $type) . '[' . max($n, 1) . ']');
        foreach (array_values($values) as $i => $v) {
            $buf[$i] = $isSize ? (int) $v : (float) $v;
        }
        return $buf;
    }

    /** @return list<array{string, string}> */
    private static function signature(string $name): array
    {
        if (!isset(self::$signatures[$name])) {
            $code = (string) file_get_contents(__DIR__ . '/declarations.h');
            if (preg_match('/int32_t ' . preg_quote($name, '/') . '\(([^)]*)\);/', $code, $m) !== 1) {
                throw new NufftException(ErrorKind::Internal, $name, 'the function is not declared');
            }
            $list = [];
            foreach (explode(',', $m[1]) as $p) {
                preg_match('/(.*?)(\w+)$/', trim($p), $mm);
                $list[] = [trim($mm[1]), $mm[2]];
            }
            self::$signatures[$name] = $list;
        }
        return self::$signatures[$name];
    }

    /** @param list<float|int> $v */
    private static function rows(array $v, int $per, string $what): int
    {
        if (count($v) % $per !== 0) {
            throw new NufftException(ErrorKind::Length, $what, 'the length must be a multiple of ' . $per, 0, count($v));
        }
        return intdiv(count($v), $per);
    }

    /**
     * Calls one function of the C library with named inputs.
     *
     * @param array<string, mixed> $in
     * @return array{0: list<float>, 1: list<float>}
     */
    private static function go(string $base, bool $single, array $in): array
    {
        if (preg_match(self::NAME_RE, $base, $m) !== 1) {
            throw new NufftException(ErrorKind::Internal, $base, 'the function name has no known form');
        }
        $type = (int) $m[2];
        $dim = ($m[4] ?? '') !== '' ? (int) $m[4] : 1;
        $isNufft = $m[1] === 'nufft';
        $isBatch = ($m[5] ?? '') !== '';
        $isU = ($m[6] ?? '') !== '';
        $isT3 = $isNufft && $type === 3;
        $isGrid = isset($in['shape']);
        $ffi = Library::ffi();
        $name = $single ? $base . '_f32' : $base;
        $t = $single ? 'float' : 'double';
        $sfx = $single ? '_f32' : '';

        $nPoints = self::rows($in['points'], $dim, 'points');
        $cellsIn = isset($in['strengths']) ? $in['strengths'] : ($in['modes'] ?? []);
        $nIn = self::rows($cellsIn, 2, isset($in['strengths']) ? 'strengths' : 'modes');
        $nTargets = isset($in['targets']) ? self::rows($in['targets'], $dim, 'targets') : 0;
        $count = (int) ($in['count'] ?? 1);
        $cells = 1;
        if ($isGrid) {
            $cells = array_product(array_map('intval', self::shapeArg($in['shape'], $dim)[0][1]));
        }
        if ($isBatch && $count < 1) {
            throw new NufftException(ErrorKind::InvalidInput, 'count', 'must be at least 1', 1, $count);
        }
        if ($type === 1) {
            $nModes = $isGrid ? $cells : (int) ($in['nModes'] ?? 0);
            $nOut = $isBatch ? $nModes * $count : $nModes;
            $nVar = $nModes;
            $mScratch = $nModes;
        } else {
            $nOut = $isBatch ? $nPoints * $count : $nPoints;
            $nVar = $nPoints;
            if ($isBatch && $nIn % $count !== 0) {
                throw new NufftException(ErrorKind::Length, 'modes', 'must hold count vectors', $count, $nIn);
            }
            $mScratch = $isBatch ? intdiv($nIn, $count) : $nIn;
        }
        if ($isT3) {
            $nOut = $nTargets;
            $nVar = $nTargets;
        }
        $nScratch = 0;
        $eps = (float) ($in['eps'] ?? 0.0);
        $hasScratch = false;
        foreach (self::signature($name) as [, $pn]) {
            $hasScratch = $hasScratch || $pn === 'scratch';
        }
        if ($hasScratch) {
            $nScratch = self::scratchFor($isGrid, $isT3, $dim, $single, $in, $isU ? 2 * $mScratch + 1 : $mScratch, $eps);
        }

        $keep = [];
        $outBuf = null;
        $varBuf = null;
        $args = [];
        $err = $ffi->new('rm_nufft_error[1]');
        foreach (self::signature($name) as [$ctype, $pn]) {
            switch ($pn) {
                case 'points':
                case 'std_points':
                case 'targets':
                    $buf = self::buffer($ffi, $t, $in[lcfirst(str_replace('_', '', ucwords($pn, '_')))]);
                    $keep[] = $buf;
                    $args[] = $buf;
                    break;
                case 'strengths':
                case 'modes':
                case 'std_strengths':
                    $buf = self::buffer($ffi, $t, $in[lcfirst(str_replace('_', '', ucwords($pn, '_')))]);
                    $keep[] = $buf;
                    $args[] = $ffi->cast('rm_nufft_complex' . $sfx . '*', \FFI::addr($buf));
                    break;
                case 'shape':
                    $buf = self::buffer($ffi, $t, $in['shape'], true);
                    $keep[] = $buf;
                    $args[] = $buf;
                    break;
                case 'out':
                    $outBuf = $ffi->new($t . '[' . max(2 * $nOut, 1) . ']');
                    $args[] = $ffi->cast('rm_nufft_complex' . $sfx . '*', \FFI::addr($outBuf));
                    break;
                case 'variance':
                    $varBuf = $ffi->new($t . '[' . max(3 * $nVar, 1) . ']');
                    $args[] = $ffi->cast('rm_nufft_complex_variance' . $sfx . '*', \FFI::addr($varBuf));
                    break;
                case 'scratch':
                    $buf = $ffi->new($t . '[' . max(2 * $nScratch, 1) . ']');
                    $keep[] = $buf;
                    $args[] = $ffi->cast('rm_nufft_complex' . $sfx . '*', \FFI::addr($buf));
                    break;
                case 'order_buf':
                    $buf = $ffi->new('size_t[' . max($nPoints, 1) . ']');
                    $keep[] = $buf;
                    $args[] = $buf;
                    break;
                case 'sign_flag':
                    $args[] = $in['sign']->value;
                    break;
                case 'mode_order':
                    $args[] = $in['modeOrder']->value;
                    break;
                case 'count':
                    $args[] = $count;
                    break;
                case 'eps':
                    $args[] = $eps;
                    break;
                case 'error':
                    $args[] = $err;
                    break;
                default:
                    $args[] = self::lengthArg($pn, $in, $dim, $nPoints, $nOut, $nVar, $nScratch, $nTargets, $nIn);
            }
        }
        self::check($ffi->$name(...$args), $err);
        $values = self::read($outBuf, 2 * $nOut);
        return [$values, $varBuf === null ? [] : self::read($varBuf, 3 * $nVar)];
    }

    /** @param array<string, mixed> $in */
    private static function lengthArg(string $pn, array $in, int $dim, int $nPoints, int $nOut, int $nVar, int $nScratch, int $nTargets, int $nIn): int
    {
        return match ($pn) {
            'n_points' => $nPoints,
            'n_strengths', 'n_modes' => $nIn,
            'n_std_strengths' => self::rows($in['stdStrengths'], 2, 'std_strengths'),
            'n_std_points' => self::rows($in['stdPoints'], $dim, 'std_points'),
            'n_targets' => $nTargets,
            'n_out' => $nOut,
            'n_variance' => $nVar,
            'n_scratch' => $nScratch,
            'n_order' => $nPoints,
            default => throw new NufftException(ErrorKind::Internal, $pn, 'the argument is not known'),
        };
    }

    /** @param array<string, mixed> $in */
    private static function scratchFor(bool $grid, bool $t3, int $dim, bool $single, array $in, int $m, float $eps): int
    {
        if ($grid) {
            return $dim === 2
                ? self::gridScratchLen2d($in['shape'], $eps, $single)
                : self::gridScratchLen3d($in['shape'], $eps, $single);
        }
        if ($t3) {
            return match ($dim) {
                1 => self::nufft3ScratchLen1d($in['points'], $in['targets'], $eps, $single),
                2 => self::nufft3ScratchLen2d($in['points'], $in['targets'], $eps, $single),
                default => self::nufft3ScratchLen3d($in['points'], $in['targets'], $eps, $single),
            };
        }
        return self::scratchLen($m, $eps, $single);
    }

    /** @return list<float> */
    private static function read(?\FFI\CData $buf, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $buf[$i];
        }
        return $out;
    }

    private static function check(int $status, \FFI\CData $err): void
    {
        if ($status === 0) {
            return;
        }
        $e = $err[0];
        $kind = ErrorKind::tryFrom((int) $e->kind) ?? ErrorKind::tryFrom($status) ?? ErrorKind::Internal;
        throw new NufftException($kind, \FFI::string($e->name), \FFI::string($e->reason), (int) $e->expected, (int) $e->found);
    }
}
