<?php

declare(strict_types=1);

// Runs the example of php/README.md and compares its output with the output on the page.
// The line `require 'vendor/autoload.php';` is the Composer form; the test uses the autoloader of
// this folder in its place. The test also checks that the page names each public method.

require __DIR__ . '/common.php';

$page = (string) file_get_contents(repo_root() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says that the package is in preparation');

check(preg_match('/## Example\n\n```php\n(.*?)\n```\n\nOutput:\n\n```\n(.*?)\n```/s', $page, $m) === 1, 'the page has no example with its output');
[, $code, $expected] = $m;
check(str_contains($code, "require 'vendor/autoload.php';"), 'the example does not load the package with the Composer autoloader');
$code = str_replace("require 'vendor/autoload.php';", "require '" . repo_root() . "/php/src/autoload.php';", $code);

$dir = repo_root() . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0o777, true);
}
$file = $dir . '/page_example.php';
file_put_contents($file, $code . "\n");

$proc = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1', $file], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
check(is_resource($proc), 'cannot start php');
$out = stream_get_contents($pipes[1]);
$err = stream_get_contents($pipes[2]);
$status = proc_close($proc);
check($status === 0, "the example exits with $status: $err$out");
check($err === '', "the example wrote to stderr: $err");
check(trim($out) === trim($expected), "the output of the example differs from the page.\nGot:\n$out\nPage:\n$expected");

$missing = [];
foreach ((new ReflectionClass(RiceMath\Nufft\Nufft::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
    if ($method->isStatic() && !str_contains($page, '`' . $method->getName())) {
        $missing[] = $method->getName();
    }
}
check($missing === [], 'the page does not name: ' . implode(', ', $missing));

echo "page ok\n";
