<?php

declare(strict_types=1);

// Each function of the C headers needs a call in php/src/ or a line in php/not-in-this-package.tsv.

require __DIR__ . '/common.php';

/**
 * Return the functions that have no call and no reason.
 *
 * @param list<string> $names  function names of the C headers
 * @param string       $source the text of the PHP wrapper
 * @param list<string> $listed function names of the tsv file
 * @return list<string>
 */
function uncovered(array $names, string $source, array $listed): array
{
    $missing = [];
    foreach ($names as $name) {
        $base = preg_replace('/_f32$/', '', $name);
        if (!str_contains($source, "'$base'") && !in_array($name, $listed, true)) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$names = [];
foreach (glob(repo_root() . '/capi/include/*.h') ?: [] as $header) {
    preg_match_all('/\bint32_t\s+(rm_nufft_\w+)\s*\(/', (string) file_get_contents($header), $m);
    $names = array_merge($names, $m[1]);
}
check($names !== [], 'no function found in the C headers');

$source = '';
foreach (glob(repo_root() . '/php/src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
$listed = [];
foreach (file(repo_root() . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $f = explode("\t", $line);
    check(count($f) === 2 && $f[1] !== '', "a line of not-in-this-package.tsv needs a function, a tab and a reason: $line");
    check(in_array($f[0], $names, true), "not-in-this-package.tsv names {$f[0]}, which is not in the headers");
    $listed[] = $f[0];
}

$missing = uncovered($names, $source, $listed);
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));

// The check itself: a function with no call and no line must fail and be named.
$fake = uncovered([...$names, 'rm_nufft_bulk_unknown'], $source, $listed);
check($fake === ['rm_nufft_bulk_unknown'], 'the check does not name a function with no call');

echo 'coverage ok: ', count($names), " header functions, ", count($listed), " in the tsv file\n";
