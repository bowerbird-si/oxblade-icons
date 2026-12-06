# oxblade-icons

Render inline SVG icons in Rust and oxblade with the same class and attribute rules as Blade Icons.

The renderer ports [`blade-ui-kit/blade-icons`](https://github.com/driesvints/blade-icons). It resolves an icon name such as `heroicon-o-home` to an SVG, merges default and per-call classes
and attributes the way Blade Icons does, and returns the `<svg>` markup. It works from plain Rust, from
[oxblade](https://oss.bowerbird.si/oxblade/) templates, and from a Laravel for Rust application.
Icon artwork comes from separate crates in
[oxblade-icon-sets](https://oss.bowerbird.si/oxblade-icon-sets/), or from your own SVGs.

Install the renderer with `cargo add oxblade-icons`.

## Start

| If you want to… | Read |
| --- | --- |
| Install the package and render a first icon | [Getting started](getting-started.md) |

## Guides

| If you want to… | Read |
| --- | --- |
| Register generated sets, your own SVGs, defaults and fallbacks | [Icon sets](icon-sets.md) |
| Pass classes and attributes, add titles and labels, handle errors | [Rendering icons](rendering.md) |
| Use `svg()`, `@svg`, `<x-icon>` and `<x-heroicon-o-home />` in templates | [Blade templates](blade.md) |
| Register icons, config and commands in Laravel for Rust | [Laravel](laravel.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Copy complete recipes for buttons, custom SVGs, fallbacks, multi-set setups and CI checks | [Cookbook](cookbook.md) |

## Migrating, security and troubleshooting

| If you want to… | Read |
| --- | --- |
| Find the Rust equivalent of a Blade Icons call or config key | [Migrating from PHP](migrating-from-php.md) |
| Understand the SVG trust boundary, escaping and attribute rules | [Security](security.md) |
| Fix common build, lookup, fallback and attribute errors | [Troubleshooting](troubleshooting.md) |
