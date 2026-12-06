# Icon sets

A registry holds one or more icon sets; this page shows how to register generated sets and your own SVGs, and how defaults and fallbacks work.

## Generated sets

[oxblade-icon-sets](https://oss.bowerbird.si/oxblade-icon-sets/) publishes one `no_std`, zero-dependency crate per icon collection. Each crate is plain data: it doesn't depend on `oxblade-icons`, and `oxblade-icons` only includes sets you register. `icon_set!` takes the crate or module path, checks `FORMAT == 1` at compile time, and returns an `IconSet` with the set's name, prefix, upstream source and licence notice:

```rust
use oxblade_icons::{Icons, icon_set};

let icons = Icons::builder()
    .set(icon_set!(oxblade_heroicons))
    .set(icon_set!(oxblade_lucide))
    .set(icon_set!(oxblade_fa::solid))
    .build()?;
```

`icon_set!` takes one crate or submodule per call; call `.set(...)` once per set.

| Crate | Registration | Prefix | Names look like |
| --- | --- | --- | --- |
| `oxblade-heroicons` | `icon_set!(oxblade_heroicons)` | `heroicon` | `heroicon-o-home`, `heroicon-s-home`, `heroicon-m-home`, `heroicon-c-home` |
| `oxblade-lucide` | `icon_set!(oxblade_lucide)` | `lucide` | `lucide-map-pin` |
| `oxblade-phosphor` | `icon_set!(oxblade_phosphor)` | `phosphor` | `phosphor-house`, `phosphor-house-bold`, `phosphor-house-duotone` |
| `oxblade-tabler` | `icon_set!(oxblade_tabler)` | `tabler` | `tabler-home`, `tabler-home-filled`, `tabler-home-f` |
| `oxblade-bootstrap-icons` | `icon_set!(oxblade_bootstrap_icons)` | `bi` | `bi-house`, `bi-house-fill` |
| `oxblade-feather` | `icon_set!(oxblade_feather)` | `feathericon` | `feathericon-home` |
| `oxblade-fa` | `icon_set!(oxblade_fa::solid)`, `::regular`, `::brands` | `fas`, `far`, `fab` | `fas-house`, `far-bell`, `fab-github` |
| `oxblade-lucide-lab` | `icon_set!(oxblade_lucide_lab)` | `lucidelab` | `lucidelab-avocado` |

See the [set catalogue](https://oss.bowerbird.si/oxblade-icon-sets/docs/sets/) for exact key counts, naming conventions and upstream versions, and the [gallery](https://oss.bowerbird.si/oxblade-icon-sets/docs/gallery/) to browse Heroicons and Lucide names.

## Licence notices

Generated sets carry their upstream notices. `Icons::notices()` returns each registered set's notice once,
and `IconSet::provenance()` returns the pinned source, for example
`mallardduck/blade-lucide-icons 2.0.38 (Lucide 1.66.0)`. If you publish a page or binary that includes the
artwork (especially CC BY 4.0 icons from `oxblade-fa` or ISC icons from `oxblade-lucide`), preserve the
notices; each set crate's `NOTICE` file has the full text.

```rust
for notice in icons.notices() {
    println!("{} ({})", notice.title, notice.spdx);
}
```

## Your own SVGs

Icon sources are trusted SVG markup: the renderer inlines them as they are. Register files you ship with
the application, never SVGs that users upload, unless you have validated them yourself. See
[Security](security.md) for the exact trust boundary.

From a static slice, sorted by key:

```rust
use oxblade_icons::{IconSet, Icons};

static BRAND: &[(&str, &str)] = &[
    ("flags/be", include_str!("../icons/flags/be.svg")),
    ("logo", include_str!("../icons/logo.svg")),
];

let icons = Icons::builder()
    .set(IconSet::from_static("brand", "brand", BRAND))
    .build()?;
icons.icon("brand-logo")?;
icons.icon("brand-flags.be")?; // a dot in the name is a subfolder
```

The slice must be sorted in ascending byte order by key, because lookups use a binary search. Write subfolders with `/` in the key and with `.` in the icon name, as in Blade Icons.

From a lookup function, when the SVGs live somewhere else:

```rust
use std::borrow::Cow;
use oxblade_icons::IconSet;

let set = IconSet::from_lookup("brand", "brand", |key| {
    my_assets::get(&format!("{key}.svg")).map(Cow::Borrowed)
});
```

The function receives a checked key such as `logo` or `flags/be`: names that are empty, contain `..`, `/`
or other characters outside ASCII letters, digits, `-` and `_` are rejected before it is called. A lookup set
can't enumerate its keys, so `Icons::names` and `icons:list` return nothing for it.

With the `laravel` feature, `oxblade_icons::laravel::embedded_set(name, prefix, folder)` registers a folder
embedded with `laravel::embed!` in the same way.

## How names resolve

When you look up an icon name:

1. The name is validated as one or more non-empty ASCII segments (`A-Z`, `a-z`, `0-9`, `-`, `_`) separated by `.`.
2. If any registered set has a non-empty prefix matching `<prefix>-`, the **longest matching prefix** wins and the remainder is looked up in that set (with `.` converted to `/`).
3. If the bare name equals a registered prefix exactly, it is looked up under that key inside that set.
4. Otherwise, if a set named `default` is registered, it receives the whole name.

An empty prefix (`""`) is valid for a set, but it does not register a Blade prefix component tag.

## The default set

A set named `default` catches names whose prefix matches no set. With a `default` set registered,
`icons.icon("foreign-flag")` looks up `foreign-flag` in it. This follows Blade Icons, where the default set
has no prefix.

## Defaults

Classes and attributes can be set for every icon and for each set:

```rust
use oxblade_icons::{Attributes, Icons, icon_set};

let icons = Icons::builder()
    .class("icon")
    .attributes(Attributes::new().set("focusable", "false"))
    .set(icon_set!(oxblade_heroicons).class("size-6"))
    .build()?;
```

Classes join in order: global, then set, then the class passed to the call. Attributes merge in the same
order; a later value for the same name replaces an earlier one and keeps its position. If the call passes a
`class` attribute inside the `Attributes` bag itself (rather than the `class` argument), that value is used verbatim and the global/set default classes are ignored, as in PHP.

## Fallbacks

A fallback is shown when an icon is missing. A set's fallback is a key within that set, without its
prefix; the global fallback is a full icon name:

```rust
let icons = Icons::builder()
    .set(icon_set!(oxblade_lucide).fallback("circle-help"))
    .fallback("lucide-circle-help")
    .build()?;
```

Resolution tries the exact icon first, then the set's fallback, then the global fallback (using the fallback icon's own set defaults).

`build()` checks every fallback target at startup without following chained fallbacks, failing with `Error::UnknownFallback` if a target does not exist (or `Error::InvalidName` if a per-set fallback key is malformed). Pass `""` to disable either fallback; `"0"` also disables the global fallback to match PHP's truthiness check.

`Icons::has` and `icons:check` report exact matches only; fallbacks do not count. Malformed icon names and invalid SVG markup return errors directly rather than falling back.
