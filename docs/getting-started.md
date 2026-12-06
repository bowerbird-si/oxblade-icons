# Getting started

Add oxblade-icons and a generated icon set to a Rust project, build a registry once at startup, and render your first inline SVG icon.

## Install

Add the renderer and whichever icon set crate you need:

```toml
[dependencies]
oxblade-icons = "0.1"
oxblade-lucide = "0.1"
```

All eight generated icon sets (`oxblade-heroicons`, `oxblade-lucide`, `oxblade-phosphor`, `oxblade-tabler`, `oxblade-bootstrap-icons`, `oxblade-feather`, `oxblade-fa` and `oxblade-lucide-lab`) are published from [oxblade-icon-sets](https://oss.bowerbird.si/oxblade-icon-sets/).

Choose the Cargo features that match your application. The table describes this checkout.
If you install the published 0.1 release from the snippet above, it uses oxblade and oxblade-laravel 0.2.

| Feature | Default | Adds |
| --- | --- | --- |
| `blade` | yes | `blade::register` for [oxblade](https://oss.bowerbird.si/oxblade/) 0.3 templates (`svg()`, `@svg`, `<x-icon>`, `<x-{prefix}-{icon}>`) |
| `laravel` | no | `laravel::IconsServiceProvider`, `IconsConfig`, `embedded_set` and console commands for Laravel for Rust 0.2 with oxblade-laravel 0.3 |

For the dependency-free core renderer alone (no template engine), turn off default features:

```toml
[dependencies]
oxblade-icons = { version = "0.1", default-features = false }
```

## Render an icon

Build an `Icons` registry once at startup and keep it for the lifetime of the process (for example in an `Arc<Icons>` or the Laravel service container):

```rust
use oxblade_icons::{Attributes, Icons, icon_set};

fn main() -> oxblade_icons::Result<()> {
    let icons = Icons::builder()
        .set(icon_set!(oxblade_lucide))
        .class("icon")
        .build()?;

    let svg = icons.svg("lucide-map-pin", "w-4", Attributes::new().decorative())?;
    println!("{svg}");
    Ok(())
}
```

`icon_set!(oxblade_lucide)` turns the generated crate into a registered set with the name `lucide`, the prefix `lucide`, and its upstream licence notice. The name `lucide-map-pin` resolves `map-pin` in the set whose prefix is `lucide`. The output is the Lucide SVG with `class="icon w-4"` and `aria-hidden="true"` added to its `<svg>` element.

`build()` validates the configuration up front: set names and prefixes must be unique and well-formed, and every configured fallback must resolve to an existing icon. Configuration mistakes fail at startup instead of when a user opens a page.

## Render without a set crate

To try the renderer with inline SVG data (the same program runs in CI as [`examples/quickstart.rs`](../crates/oxblade-icons/examples/quickstart.rs)):

```rust
use oxblade_icons::{Attributes, IconSet, Icons};

fn main() -> oxblade_icons::Result<()> {
    static ICONS: &[(&str, &str)] = &[("dot", "<svg><circle cx=\"8\" cy=\"8\" r=\"2\"/></svg>")];
    let icons = Icons::builder()
        .set(IconSet::from_static("demo", "demo", ICONS))
        .build()?;
    println!(
        "{}",
        icons.svg_with("demo-dot", Attributes::new().size(16).decorative())?
    );
    Ok(())
}
```

## Next

- [Icon sets](icon-sets.md): all generated sets, your own SVGs, defaults and fallbacks.
- [Rendering icons](rendering.md): attribute bags, titles, accessible labels and error variants.
- [Blade templates](blade.md): rendering icons in oxblade with `svg()`, `@svg`, `<x-icon>` and prefix tags.
- [Laravel](laravel.md): registering `IconsServiceProvider`, `IconsConfig` and console commands.
- [Cookbook](cookbook.md): complete recipes for accessible buttons, custom brand SVGs, dynamic icons and CI checks.
