# Migrating from PHP

This page lists each blade-ui-kit/blade-icons call and its Rust equivalent, for code moving from PHP.

## Side-by-side example

PHP (`blade-ui-kit/blade-icons`):

```php
$html = svg('heroicon-o-home', 'size-6', ['aria-hidden' => 'true'])->toHtml();
```

Rust (`oxblade-icons`):

```rust
use oxblade_icons::{Attributes, Icons, icon_set};

let icons = Icons::builder().set(icon_set!(oxblade_heroicons)).build()?;
let html = icons
    .svg("heroicon-o-home", "size-6", Attributes::new().decorative())?
    .to_html();
```

## Calls

| PHP | Rust |
| --- | --- |
| `svg('heroicon-o-home')` | `icons.icon("heroicon-o-home")?` |
| `svg('heroicon-o-home', 'size-6')` | `icons.svg("heroicon-o-home", "size-6", Attributes::new())?` |
| `svg('heroicon-o-home', ['width' => 24])` | `icons.svg_with("heroicon-o-home", Attributes::new().set("width", 24))?` |
| `svg('heroicon-o-home', 'size-6', ['width' => 24])` | `icons.svg("heroicon-o-home", "size-6", Attributes::new().set("width", 24))?` |
| `['x-cloak']` (value without a key) | `Attributes::new().flag("x-cloak")` |
| `->toHtml()` | `.to_html()` |
| `->strokeWidth(2)` | `.attr("stroke-width", 2)?` |
| `->name()`, `->contents()`, `->attributes()` | `.name()`, `.contents()`, `.attributes()` |
| `app(Factory::class)->all()` | `icons.sets()` |
| `app(Factory::class)->add('name', [...])` | `Icons::builder().set(IconSet::from_static(...))` |

## Templates

| PHP Blade | oxblade |
| --- | --- |
| `{{ svg('heroicon-o-home', 'size-6') }}` | the same |
| `@svg('heroicon-o-home', 'size-6')` | the same |
| `<x-icon name="heroicon-o-home" class="size-6" />` | the same |
| `<x-heroicon-o-home class="size-6" />` | the same |
| `<x-heroicon-o-home defer />` | not supported (`Error::Deferred`) |

See [Blade templates](blade.md) to register them.

## Configuration

| PHP `config/blade-icons.php` | Rust |
| --- | --- |
| `sets.heroicons.path` | `.set(icon_set!(oxblade_heroicons))` or `IconSet::from_static` |
| `sets.default.path = 'resources/svg'` | a set named `default` (see [Icon sets](icon-sets.md#the-default-set)) |
| `sets.*.prefix` | the second argument of `IconSet::from_static` / `from_lookup` |
| `sets.*.class`, `attributes`, `fallback` | `IconSet::class`, `attributes`, `fallback`, or `SetConfig` |
| `class`, `attributes`, `fallback` | `IconsBuilder::class`, `attributes`, `fallback`, or `IconsConfig` |
| `components.default` | `blade::Options::icon_component(Some("…"))` |
| `components.disabled = true` | `Options::new().set_components(false)` |
| `php artisan icons:cache`, `icons:clear` | not needed; sets are compiled in |
| `php artisan blade-icons:generate` | separate data crates from `oxblade-icon-sets` (or `IconSet::from_static` for custom sets) |

The installation package for a set, such as `blade-ui-kit/blade-heroicons`, becomes a data crate such as
`oxblade-heroicons` from [oxblade-icon-sets](https://oss.bowerbird.si/oxblade-icon-sets/).

## Behaviour to check

- A `title` from a plain string or Blade HTML value (`Value::Html`, `AttributeValue::Html`, including `e(...)`) is escaped inside `<title>`; opt in explicitly with `Trusted(...)` in Rust for PHP's exact output.
- `to_html()` doesn't add a second title when called twice.
- Attribute names starting with `on` are rejected.
- Fallbacks must exist when the registry is built.

## Upgrading from oxblade-icons 0.4

Version `0.5` updates the `blade` and `laravel` features to require `oxblade` 0.6, `oxblade-laravel` 0.6, and `laravel-rust` 0.3. Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.6"` and `laravel-rust` to `"0.3"`.

## Upgrading from oxblade-icons 0.3

Version `0.4` updates the `blade` and `laravel` features to require `oxblade` 0.5 and `oxblade-laravel` 0.5. Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.5"`; if you disable default features on `oxblade`, opt back into any of `derive`, `format`, `check`, `structural`, or `markdown` you use.

## Upgrading from oxblade-icons 0.2

Version `0.3` updates the `blade` and `laravel` features to require `oxblade` 0.4 and `oxblade-laravel` 0.4. Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.4"` and follow oxblade's 0.4 migration notes if you construct `Limits`, `Options`, `RequestContext`, or `Checker` literals.

## Upgrading from oxblade-icons 0.1

Version `0.2` has two breaking changes:

- **oxblade 0.3.4+ and fallible Blade registration:** The `blade` and `laravel` features now require `oxblade` and `oxblade-laravel` `>=0.3.4, <0.4`. `blade::register` and `blade::register_with` return `oxblade::error::Result`, so propagate the error with `?` before `.build()`. `IconsServiceProvider` propagates registration errors during Laravel boot.
- **Blade HTML values render as plain text:** `Value::Html` and `AttributeValue::Html` (including `e(...)`) no longer opt in to `oxblade_icons::Trusted` or expand replacement references in titles. Keep plain text in templates for untrusted input, or pass `Trusted(...)` explicitly from Rust when you need application-owned markup inside `<title>`.

See [Security](security.md) for the SVG trust boundary, [Troubleshooting](troubleshooting.md) for common
errors, and the README's [Differences from PHP](../README.md#differences-from-php) section for each
difference with its reason.
