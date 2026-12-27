# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.8.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.7
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-icons = "0.7"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
oxblade-icons = "0.8"
```

## [0.7.0] - 2026-12-22

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands, feature table and requirement lines in the README and the guides name the current versions.

### Migration from 0.6

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-icons = "0.6"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-icons = "0.7"
```

## [0.6.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.5

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
oxblade-icons = "0.5"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-icons = "0.6"
```


## [0.5.1] - 2026-12-14

### Added

- `Icons::svg_exact` is available without the `blade` feature and renders by explicit set prefix and icon name.

## [0.5.0] - 2026-12-11

### Changed

- **Breaking:** The `blade` and `laravel` features now require `oxblade` 0.6, `oxblade-laravel` 0.6, and
  `laravel-rust` 0.3, replacing 0.5 and 0.2.

### Migration from 0.4

Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.6"` and
`laravel-rust` to `"0.3"`.

## [0.4.0] - 2026-12-08

### Changed

- **Breaking:** The `blade` and `laravel` features now require `oxblade` 0.5 and `oxblade-laravel` 0.5,
  replacing 0.4.

### Migration from 0.3

Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.5"`. If your
application disables default features on `oxblade` (`default-features = false`), opt back into any of
`derive`, `format`, `check`, `structural`, or `markdown` that you use.

## [0.3.0] - 2026-12-08

### Changed

- **Breaking:** The `blade` and `laravel` features now require `oxblade` 0.4 and `oxblade-laravel` 0.4,
  replacing `>=0.3.4, <0.4`.

### Migration from 0.2

Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.4"`, and follow
oxblade's 0.4 migration notes if you construct `Limits`, `Options`, `RequestContext`, or `Checker`
literals directly.

## [0.2.0] - 2026-12-06

### Changed

- **Breaking:** The `blade` and `laravel` features now require `oxblade` and `oxblade-laravel`
  `>=0.3.4, <0.4`, replacing 0.2. `blade::register` and `blade::register_with` now return
  `oxblade::error::Result` because directive registration can fail.

### Security

- **Breaking:** Blade HTML values (`Value::Html` and `AttributeValue::Html`), including the result of
  `e(...)`, now render as plain text in icon titles and attributes. They no longer opt in to
  `oxblade_icons::Trusted` or expand replacement references in titles.

### Migration from 0.1

Update your application's direct `oxblade` and `oxblade-laravel` dependencies to
`">=0.3.4, <0.4"`.

Before, choose either registration call:

```rust
let env = blade::register(builder, icons).build();
// Or, with custom component options:
let env = blade::register_with(builder, icons, &options).build();
```

After, handle the error in either call before building:

```rust
let env = blade::register(builder, icons)?.build();
// Or, with custom component options:
let env = blade::register_with(builder, icons, &options)?.build();
```

Laravel apps still add `IconsServiceProvider` as before. Blade registration errors now
propagate out of application boot. The core renderer and template syntax are unchanged.

If you relied on Blade's HTML marker to pass application-owned markup through an icon title,
move that render to Rust. Before, the template passed the HTML value directly:

```blade
{{ svg('demo-dot', { title: title_html }) }}
```

In Rust, opt in explicitly:

```rust
let svg = icons.svg_with(
    "demo-dot",
    Attributes::new().set("title", Trusted("Home <b>(1)</b>")),
)?;
```

Keep using plain text for titles and attributes that come from user input.

## [0.1.0] - 2026-12-05

### Added

- The package scaffold.
- port Blade Icons rendering and oxblade integration
