# Getting started

This page adds oxblade-icons and a generated icon set to a Rust project and renders a first icon.

## Install

The package isn't on crates.io yet. Add it from Git, together with the icon set you want:

```toml
[dependencies]
oxblade-icons = { git = "https://github.com/bowerbird-si/oxblade-icons" }
oxblade-lucide = { git = "https://github.com/bowerbird-si/oxblade-icon-sets" }
```

`oxblade-heroicons` comes from the same repository. The `blade` feature (on by default) adds the oxblade
template integration; `laravel` adds the service provider. See [the features table](https://github.com/bowerbird-si/oxblade-icons#installation-and-configuration).

## Render an icon

Build a registry once, at startup, and keep it for the life of the program:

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

`icon_set!(oxblade_lucide)` turns the generated crate into a registered set with the name `lucide` and the
prefix `lucide`. The name `lucide-map-pin` means "the `map-pin` icon in the set whose prefix is
`lucide`". The output is the Lucide SVG with `class="icon w-4"` and `aria-hidden="true"` added to its
`<svg>` element.

`build()` checks the configuration: set names and prefixes must be unique and well-formed, and every
fallback must resolve. A mistake fails at startup instead of on a page.

## Next

- [Icon sets](icon-sets.md): Heroicons names, your own SVGs, per-set defaults and fallbacks.
- [Rendering icons](rendering.md): attributes, titles and errors.
- [Blade templates](blade.md): the same icons from oxblade.
