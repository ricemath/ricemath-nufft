<?php

declare(strict_types=1);

// The loader tries RICEMATH_NUFFT_LIB, then php/lib/, then the system search, and names what it tried.

require __DIR__ . '/common.php';

/** Run a PHP snippet in a new process with the given RICEMATH_NUFFT_LIB; return [exit code, output]. */
function run_snippet(string $code, ?string $lib): array
{
    $env = ['PATH' => (string) getenv('PATH'), 'LD_LIBRARY_PATH' => ''];
    if ($lib !== null) {
        $env['RICEMATH_NUFFT_LIB'] = $lib;
    }
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, repo_root(), $env);
    check(is_resource($proc), 'cannot start php');
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    return [proc_close($proc), $out];
}

$prefix = 'require ' . var_export(repo_root() . '/php/src/autoload.php', true) . ';';
$load = $prefix . 'try { RiceMath\Nufft\Library::ffi(); echo "LOADED"; } catch (RiceMath\Nufft\NufftException $e) { echo $e->getMessage(); }';

$missing = '/nonexistent/dir/' . RiceMath\Nufft\Library::fileName();
[, $out] = run_snippet($load, $missing);
check(str_contains($out, 'Library'), "kind of a loader error is not named: $out");
check(str_contains($out, $missing), "the exception does not name the path of RICEMATH_NUFFT_LIB: $out");
check(str_contains($out, '/php/lib/'), "the exception does not name php/lib/: $out");
check(str_contains($out, RiceMath\Nufft\Library::fileName()), "the exception does not name the system search: $out");

$good = getenv('RICEMATH_NUFFT_LIB');
if (is_string($good) && $good !== '') {
    [, $out] = run_snippet($load, $good);
    check($out === 'LOADED', "the library of RICEMATH_NUFFT_LIB did not load: $out");
}

echo "loader ok\n";
