<?php

declare(strict_types=1);

namespace RiceMath\Nufft;

/** Finds and loads the C library, one time for each process. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** @var list<string> */
    private static array $tried = [];

    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_nufft_capi.dylib',
            'Windows' => 'ricemath_nufft_capi.dll',
            default => 'libricemath_nufft_capi.so',
        };
    }

    /** The FFI object of the C library. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new NufftException(ErrorKind::Library, '', 'the PHP extension ffi is not loaded');
        }
        $code = (string) file_get_contents(__DIR__ . '/declarations.h');
        $candidates = [];
        $env = getenv('RICEMATH_NUFFT_LIB');
        if (is_string($env) && $env !== '') {
            $candidates[] = $env;
        }
        $candidates[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $candidates[] = self::fileName();
        self::$tried = [];
        foreach ($candidates as $path) {
            if (str_contains($path, '/') && !is_file($path)) {
                self::$tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                self::$ffi = \FFI::cdef($code, $path);
                return self::$ffi;
            } catch (\FFI\Exception $e) {
                self::$tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new NufftException(
            ErrorKind::Library,
            'RICEMATH_NUFFT_LIB',
            'the C library did not load; tried: ' . implode('; ', self::$tried),
        );
    }
}
