# Blade templates

Register the `svg()` helper, `@svg` directive, `<x-icon>`, and per-set icon components in `oxblade` templates.

The `blade` feature wires all four Blade Icons forms into an `oxblade` environment against your compiled icon registry.

## Install

```toml
[dependencies]
oxblade = ">=0.3.4, <0.4"
oxblade-icons = "0.2"
```

## Register

Build the registry, then pass it to `blade::register` while building the oxblade environment:

```rust
use std::sync::Arc;

use oxblade::{engine::Environment, loader::MemoryLoader};
use oxblade_icons::{IconSet, Icons, blade};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder()
        .set(IconSet::from_static("demo", "demo", &[("dot", "<svg/>")]))
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    let html = env.render_str("<x-demo-dot />", Default::default())?;
    assert_eq!(html, "<svg/>");
    println!("{html}");
    Ok(())
}
```

This example runs in CI as [examples/blade.rs](../crates/oxblade-icons/examples/blade.rs).
`blade::register` and `blade::register_with`
return an oxblade error if the engine cannot register `@svg`, for example when it is already reserved
as a block directive's closing tag. In a Laravel for Rust application, use the
[service provider](laravel.md) instead. It registers the same extensions.

## The four forms

```blade
{{ svg('heroicon-o-home', 'size-6') }}
@svg('heroicon-o-home', 'size-6')
<x-icon name="heroicon-o-home" class="size-6" />
<x-heroicon-o-home class="size-6" />
```

All four render the same `<svg class="size-6" …>` markup. Use an oxblade map for attributes:

```blade
@svg('heroicon-o-home', 'size-6', { title: 'Home' })
```

| Form | Arguments | Missing icon |
| --- | --- | --- |
| `svg(name, …)` helper | the icon name, then a class string, an attribute map, or a class string and a map | uses fallbacks, then fails the render |
| `@svg(name, …)` directive | the same as the helper | uses fallbacks, then fails the render |
| `<x-icon name="…">` | `name`, then any attributes; `class` becomes the call's class | uses fallbacks, then fails the render |
| `<x-{prefix}-{icon}>` | any attributes | fails the render; fallbacks are not used |

The prefix component fails on a missing icon because in Blade Icons a component only exists for an icon
that exists. The other forms fall back like `Icons::svg`.

Component attributes follow oxblade's usual rules: a bare attribute such as `x-cloak` arrives as `true` and
renders as `x-cloak="1"`. All four forms treat values marked as HTML by oxblade, including the result
of `e(...)`, as plain text in titles and other attributes. Already-encoded entities are not decoded.
Only the Rust API can opt in to `oxblade_icons::Trusted`.

## Options

`blade::register_with` takes `blade::Options` to change which components are installed:

```rust
use oxblade_icons::blade::{self, Options};

let options = Options::new()
    .icon_component(Some("svg-icon")) // <x-svg-icon name="…"> instead of <x-icon>
    .set_components(true);            // keep <x-heroicon-o-home />
let env = blade::register_with(Environment::builder(MemoryLoader::new()), Arc::new(icons), &options)?.build();
```

`icon_component(None)` leaves out the generic component, and `set_components(false)` leaves out the prefix
components. The helper and the directive are always registered.

## Rendering is the same as in Rust

Every form calls the same registry, so defaults, fallbacks, titles, attribute checks and errors work as
described in [Rendering icons](rendering.md). There is no `defer` support in templates either.
