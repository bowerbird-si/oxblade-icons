<?php

// Runs each case through blade-ui-kit/blade-icons with test-only SVGs.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use BladeUI\Icons\Exceptions\SvgNotFound;
use BladeUI\Icons\Factory;
use BladeUI\Icons\IconsManifest;
use Illuminate\Filesystem\Filesystem;

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

foreach (glob($casesDir . '/*.json') ?: [] as $file) {
    $group = basename($file, '.json');
    $cases = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($cases['cases'] as $case) {
        $out[] = ['id' => $case['id'], 'out' => dispatch($case, $group === 'sets')];
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents("$outDir/$group.json", json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
}

/** @param array<string, mixed> $case */
function dispatch(array $case, bool $real): mixed
{
    $fs = new Filesystem();
    $factory = new Factory($fs, new IconsManifest($fs, sys_get_temp_dir() . '/oxblade-icons-test.php'), config: $real ? [] : [
        'class' => ' base ',
        'attributes' => ['z' => 1, 'global-flag'],
        'fallback' => ($case['global_fallback'] ?? true) ? 'default-icon' : '',
    ]);
    $factory->add('default', [
        'prefix' => 'local', 'path' => __DIR__ . '/svg/default', 'class' => 'default',
    ])->add('demo', [
        'prefix' => 'demo', 'path' => __DIR__ . '/svg/demo', 'class' => 'set',
        'attributes' => ['z' => 2, 'height' => 2, 'set-flag'], 'fallback' => 'flags.be',
    ]);
    if ($real) {
        $factory->add('heroicons', [
            'prefix' => 'heroicon',
            'path' => __DIR__ . '/vendor/blade-ui-kit/blade-heroicons/resources/svg',
        ])->add('lucide', [
            'prefix' => 'lucide',
            'path' => __DIR__ . '/vendor/mallardduck/blade-lucide-icons/resources/svg/icons',
        ]);
    }
    $attributes = [];
    foreach ($case['attrs'] ?? [] as $entry) {
        if (is_string($entry)) {
            $attributes[] = $entry;
        } else {
            $attributes[$entry[0]] = $entry[1];
        }
    }
    try {
        $svg = isset($case['class'])
            ? $factory->svg($case['name'], $case['class'], $attributes)
            : $factory->svg($case['name'], $attributes);
        foreach ($case['fluent'] ?? [] as $entry) {
            if (is_string($entry)) {
                $svg->{$entry}();
            } else {
                $svg->{$entry[0]}($entry[1]);
            }
        }
        $html = $svg->toHtml();
        return $real ? ['sha256' => hash('sha256', $html), 'bytes' => strlen($html)] : $html;
    } catch (SvgNotFound $error) {
        if ($real) {
            throw $error;
        }
        return ['error' => 'not-found'];
    }
}
