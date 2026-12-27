<?php

declare(strict_types=1);

// Loads the classes of this package when Composer is not used.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Nufft\\';
    if (strncmp($class, $prefix, strlen($prefix)) !== 0) {
        return;
    }
    $file = __DIR__ . '/' . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
    if (is_file($file)) {
        require $file;
    }
});
