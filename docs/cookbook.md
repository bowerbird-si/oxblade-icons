# Cookbook

Copy complete recipes for accessible buttons, custom SVGs, dynamic icon names, multi-set setups and CI checks; each one compiles in the test suite.

## Accessible icon buttons and status badges

**Goal:** Render decorative icons next to visible button text without duplicating screen-reader announcements, and give icon-only buttons an accessible label.

**Setup:** The Rust snippet needs only the core renderer (`default-features = false` works); the Blade component needs the default `blade` feature.

When visible text next to an icon already names the action, mark the icon decorative with `Attributes::decorative()` (which sets `aria-hidden="true"`). To also add `focusable="false"` to every icon, put it in the registry's global `attributes(...)` default. When a button contains only an icon, either set `aria-label` on the `<button>` (keeping the `<svg>` decorative) or set `.label(...)` on the `<svg>` itself.

In Rust:

```rust
use oxblade_icons::{Attributes, IconSet, Icons};

static UI: &[(&str, &str)] = &[
    ("check", "<svg viewBox=\"0 0 24 24\"><path d=\"M5 13l4 4L19 7\"/></svg>"),
    ("trash", "<svg viewBox=\"0 0 24 24\"><path d=\"M3 6h18\"/></svg>"),
];

let icons = Icons::builder()
    .attributes(Attributes::new().set("focusable", "false"))
    .set(IconSet::from_static("ui", "ui", UI))
    .build()?;

// Decorative icon for use beside visible text: adds aria-hidden="true" (plus global focusable="false").
let decorative = icons.svg("ui-trash", "size-4", Attributes::new().decorative())?;

// Standalone semantic icon: sets role="img" and aria-label="Verified".
let status = icons.svg("ui-check", "size-4 text-green-600", Attributes::new().label("Verified"))?;
```

In a reusable Blade component `resources/views/components/icon-button.blade.html`:

```blade
@props(icon: String, label: String, icon_only: bool = false)
<button
    type="button"
    @if (icon_only) aria-label="{{ label }}" @endif
    {{ attributes.class(['inline-flex items-center gap-2']) }}
>
    <x-icon :name="icon" class="size-4" aria-hidden="true" focusable="false" />
    @if (!icon_only)<span>{{ label }}</span>@endif
</button>
```

Call it from any view:

```blade
{{-- Screen readers announce "Delete item" once from the visible span --}}
<x-icon-button icon="ui-trash" label="Delete item" />

{{-- Screen readers announce "Delete item" from the button's aria-label --}}
<x-icon-button icon="ui-trash" label="Delete item" :icon_only="true" />
```

**How it works and pitfalls:**

- `Attributes::decorative()` sets only `aria-hidden="true"`; it does not strip a `title` or `aria-label` inherited from global or set defaults. Keep `title` and `aria-label` out of global defaults.
- When you pass `title` in an attribute map, the renderer inserts both `title="..."` and `role="img"` on `<svg>` and adds a `<title>...</title>` child element, which also creates a browser hover tooltip. Prefer `label(...)` (`role="img"` and `aria-label`) when you do not want a native tooltip.

## Ship your own brand SVGs with subfolders

**Goal:** Register application-owned logos, payment marks or country flags alongside a generated icon set, organized in subfolders and with your own licence notice.

**Setup:** Keep your trusted SVG files in your repository. Use `IconSet::from_static` in plain Rust or `laravel::embed!` and `embedded_set` with the `laravel` feature.

In plain Rust, sort the static slice in ascending byte order by key (binary search relies on sorted order), write subfolders with `/` in the keys, and request them with `.` in icon names:

```rust
use oxblade_icons::{IconSet, Icons, Notice};

static BRAND: &[(&str, &str)] = &[
    ("flags/be", "<svg viewBox=\"0 0 3 2\"><rect width=\"1\" height=\"2\"/></svg>"),
    ("flags/nl", "<svg viewBox=\"0 0 3 2\"><rect width=\"3\" height=\"1\"/></svg>"),
    ("logo", "<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"10\"/></svg>"),
];

let brand = IconSet::from_static("brand", "brand", BRAND)
    .class("inline-block")
    .notice(Notice {
        title: "Application brand marks",
        spdx: "Proprietary",
        text: "Internal brand SVGs owned by the application.",
    });

let icons = Icons::builder().set(brand).build()?;

let logo = icons.icon("brand-logo")?.to_html();
let flag = icons.icon("brand-flags.be")?.to_html();
```

In Laravel for Rust (with `features = ["laravel"]`), embed an entire directory at compile time instead of maintaining a manual slice:

```rust
use laravel::{embed, embed::Embedded};
use oxblade_icons::laravel::{IconsServiceProvider, embedded_set};

const BRAND_SVGS: Embedded = embed!("resources/svg/brand");

// Inside Application::configure().with_providers(|providers| { ... }):
providers.add(
    IconsServiceProvider::new()
        .set(embedded_set("brand", "brand", BRAND_SVGS).class("inline-block")),
);
```

Then render `resources/svg/brand/flags/be.svg` in Blade as `<x-brand-flags.be class="h-4" />` or `@svg('brand-flags.be', 'h-4')`.

**How it works and pitfalls:**

- `IconSet::from_static` requires keys sorted in ascending byte order (`"flags/be"` before `"flags/nl"` before `"logo"`). An unsorted slice causes binary search misses.
- `embedded_set` and `IconSet::from_lookup` cannot enumerate keys, so `icons:list` and `Icons::names("brand")` return empty lists for them. `icons:check brand-flags.be` still verifies exact names.
- Never register a directory containing user-uploaded SVGs. See [Security](security.md).

## Render dynamic icon names from a database with safe fallbacks

**Goal:** Render an icon name stored on a database row (for example a category or navigation item) so missing icons fall back to a placeholder while malformed names are handled explicitly.

**Setup:** Configure a per-set or global fallback when building `Icons` (or in `IconsConfig`).

```rust
use oxblade_icons::{Attributes, Error, IconSet, Icons};

static CATALOG: &[(&str, &str)] = &[
    ("book", "<svg viewBox=\"0 0 24 24\"><path d=\"M4 4h16v16H4z\"/></svg>"),
    ("fallback", "<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>"),
];

let icons = Icons::builder()
    .set(IconSet::from_static("cat", "cat", CATALOG).fallback("fallback"))
    .fallback("cat-fallback")
    .build()?;

fn render_category_icon(icons: &Icons, stored_name: &str) -> oxblade_icons::Result<String> {
    match icons.svg(stored_name, "size-5", Attributes::new().decorative()) {
        Ok(svg) => Ok(svg.to_html()),
        // Malformed names (spaces, slashes, empty strings) never use a fallback.
        Err(Error::InvalidName(_)) => Ok(icons
            .svg("cat-fallback", "size-5", Attributes::new().decorative())?
            .to_html()),
        Err(other) => Err(other),
    }
}
```

In oxblade templates, use `<x-icon>` or `svg()` / `@svg` when rendering dynamic names:

```blade
<x-icon :name="category.icon" class="size-5" aria-hidden="true" />
```

**How it works and pitfalls:**

- Missing names that are syntactically valid (for example `"cat-removed"`) resolve through the set fallback (`"fallback"` inside `"cat"`) and then the global fallback (`"cat-fallback"`).
- Malformed names (`"../secret"`, `""`, `"cat/book"`) return `Error::InvalidName` immediately and do **not** trigger fallbacks. Validate stored icon names on write (for example with `icons.has(&name)`) and handle `Error::InvalidName` at render time if legacy data can exist.
- Do not use prefix tags (`<x-cat-removed />`) when you expect a fallback: prefix component tags intentionally require an exact icon match and fail the render on a miss, matching Blade Icons.

## Mix multiple sets with distinct defaults (including Font Awesome)

**Goal:** Combine Heroicons for UI chrome, Lucide for editor tools, and Font Awesome brands for social links, each with its own sizing class while sharing global accessibility attributes.

**Setup:** Add the set crates you use to `Cargo.toml`:

```toml
[dependencies]
oxblade-icons = "0.1"
oxblade-heroicons = "0.1"
oxblade-lucide = "0.1"
oxblade-fa = "0.1"
```

Register each set and its defaults in `Icons::builder()`:

```rust
use oxblade_icons::{Attributes, Icons, icon_set};

let icons = Icons::builder()
    .class("shrink-0")
    .attributes(Attributes::new().set("focusable", "false"))
    .set(icon_set!(oxblade_heroicons).class("size-5"))
    .set(icon_set!(oxblade_lucide).class("size-4").attributes(Attributes::new().set("stroke-width", "1.75")))
    .set(icon_set!(oxblade_fa::brands).class("size-5 fill-current"))
    .build()?;
```

In templates, each set's prefix routes to its set:

```blade
<x-heroicon-o-home />
<x-lucide-pencil class="text-slate-600" />
<x-fab-github aria-label="GitHub repository" role="img" />
```

**How it works and pitfalls:**

- `oxblade-fa` exports three submodules (`oxblade_fa::solid`, `oxblade_fa::regular`, `oxblade_fa::brands`) rather than a single root set. Pass `icon_set!(oxblade_fa::brands)`, not `icon_set!(oxblade_fa)`.
- If a call passes `class` inside `Attributes::new().set("class", "custom")` instead of the `class` parameter of `icons.svg(name, "custom", attrs)`, the explicit attribute replaces global and set classes instead of appending to them.

## Configure per-set overrides in Laravel and check icons in CI

**Goal:** Configure `IconsConfig` in a Laravel for Rust app, verify every required icon name in CI, and print third-party licence notices for your notices page.

**Setup:** Enable the `laravel` feature on `oxblade-icons`:

```toml
[dependencies]
oxblade-icons = { version = "0.1", features = ["laravel"] }
```

Configure `IconsConfig` and register `IconsServiceProvider` next to `BladeServiceProvider`:

```rust
use laravel::Application;
use oxblade_icons::{
    Attributes, IconSet, Icons,
    laravel::{IconsConfig, IconsServiceProvider, SetConfig},
};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

static UI: &[(&str, &str)] = &[
    ("help", "<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>"),
    ("home", "<svg viewBox=\"0 0 24 24\"><path d=\"M3 12l9-9 9 9\"/></svg>"),
];

let app = Application::configure()
    .with_config(|config, _| {
        config.set(IconsConfig {
            class: "icon".into(),
            attributes: Attributes::new().set("focusable", "false"),
            fallback: Some("ui-help".into()),
            sets: [(
                "ui".into(),
                SetConfig {
                    class: Some("size-5".into()),
                    ..SetConfig::default()
                },
            )]
            .into(),
            ..IconsConfig::default()
        });
    })
    .with_providers(|providers| {
        providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        providers.add(IconsServiceProvider::new().set(IconSet::from_static("ui", "ui", UI)));
    })
    .create();
```

Check icon names and export notices from the CLI in CI:

```sh
cargo run -- icons:check ui-home ui-help
cargo run -- icons:licenses
```

Or check them in an async integration test against your booted application:

```rust
#[tokio::test]
async fn required_icons_exist_and_notices_load() {
    let app = build_app();
    app.boot().await.expect("app boots");

    let icons = app.resolve::<Icons>().await;
    for required in ["ui-home", "ui-help"] {
        assert!(icons.has(required), "missing icon: {required}");
    }
    for notice in icons.notices() {
        println!("{} ({}): {}", notice.title, notice.spdx, notice.text);
    }
}
```

**How it works and pitfalls:**

- In `IconsConfig::sets`, map keys are the set **name** (such as `"heroicons"`, `"lucide"`, `"fontawesome-brands"`), not the prefix (`"heroicon"`, `"fab"`). Check `set.name()` if unsure.
- Once you call `config.set(IconsConfig { ... })`, the environment variables `ICONS_CLASS` and `ICONS_FALLBACK` are ignored. Use either `IconsConfig` or env vars, not both.
- Setting `SetConfig::attributes` to `Some(...)` replaces that set's original `IconSet::attributes` bag rather than merging into it.
- `icons:check` tests exact icon membership (`Icons::has`), ignoring fallbacks, and exits with status `1` if any name is missing. It checks existence, not whether an icon's SVG markup passes `InvalidSvg` checks; render custom SVGs in a test to verify their markup too.

## Build reusable attribute presets and override defaults

**Goal:** Share a base `Attributes` preset across a component library while tweaking or dropping single keys for specific icons.

**Setup:** Core `oxblade-icons` only (`default-features = false` works).

```rust
use oxblade_icons::{Attributes, IconSet, Icons};

static STROKE: &[(&str, &str)] = &[
    ("arrow", "<svg viewBox=\"0 0 24 24\"><path d=\"M5 12h14\"/></svg>"),
];

let icons = Icons::builder()
    .attributes(Attributes::new().set("stroke-width", "1.5").set("focusable", "false"))
    .set(IconSet::from_static("stroke", "stroke", STROKE))
    .build()?;

fn toolbar_attrs() -> Attributes {
    Attributes::new()
        .size(20)
        .set("stroke-width", "2")
        .set("data-slot", "toolbar")
}

// Replace stroke-width in place and drop data-slot from the local preset before rendering:
let compact = toolbar_attrs()
    .without("data-slot")
    .size(16)
    .decorative();

let html = icons.svg("stroke-arrow", "text-gray-700", compact)?.to_html();
```

**How it works and pitfalls:**

- `Attributes::without(name)` removes a key from that `Attributes` value only. It does **not** suppress an attribute defined in global `IconsBuilder::attributes` or set-level `IconSet::attributes`.
- Because `Attributes` preserves insertion order and replaces duplicate keys in place, `.size(20)` followed by `.size(16)` updates `width` and `height` in place instead of emitting duplicate attributes.
- On an already-resolved `Svg`, you can still chain `.attr("data-state", "open")?` or `.flag("x-cloak")?` before calling `.to_html()`.
