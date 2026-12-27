# Troubleshooting

Fix the most common build, lookup, fallback, configuration and rendering errors in oxblade-icons.

## `Error` reference (`oxblade_icons::Error`)

| Variant | Cause | Fix |
| --- | --- | --- |
| `Error::NotFound(name)` | Icon (and any configured fallback) was not found in registered sets | Check the prefix and icon key, or register the set crate |
| `Error::InvalidName(name)` | Name contains `/`, `..`, spaces, empty segments, or non-ASCII characters | Use `.` for subfolders (for example `"brand-flags.be"`) |
| `Error::InvalidAttribute(name)` | Attribute name is invalid or starts with `on` (case-insensitive) | Use safe DOM/Alpine attributes (`data-*`, `x-on:click`) or move handlers to `<button>` |
| `Error::InvalidSvg(name)` | Source SVG lacks a balanced `<svg>` root or contains disallowed tags (`<script>`, `<style>`, `<!DOCTYPE>`) | Clean the source SVG to passive presentation attributes and test in CI |
| `Error::DuplicateSet(name)` | Two sets share the same name or prefix | Give each custom set a unique name and prefix |
| `Error::UnknownFallback(name)` | Set or global `.fallback(...)` points to an icon that does not exist | Pass an unprefixed key for set fallbacks and a prefixed name for global fallbacks |
| `Error::Deferred` | Template or call passed `defer` with any value other than `false` | Remove `defer` (Blade stack deferral is not supported) |

## `Error::UnknownFallback` when calling `build()` or booting Laravel

**Cause:** A set-level `.fallback("...")` or global `.fallback("...")` points to an icon that does not exist in the registry. Unlike PHP Blade Icons (which fails at render time or recurses), `oxblade-icons` validates every fallback up front without recursion.

**Fix:**

- For a **set fallback**, pass the icon key **without** its prefix (for example `.fallback("circle-help")` on `oxblade_lucide`, not `"lucide-circle-help"`).
- For a **global fallback**, pass the **full** prefixed name (for example `.fallback("lucide-circle-help")`) and make sure that set is registered.
- Pass `""` (empty string) to disable a set or global fallback explicitly.

## `<x-heroicon-o-missing />` fails to render even though a fallback is configured

**Cause:** Prefix component tags (`<x-{prefix}-{icon} />`) intentionally require an exact icon match and never fall back, matching PHP Blade Icons where a component tag only exists for icons in the set.

**Fix:** Use `<x-icon name="heroicon-o-missing" />`, `@svg('heroicon-o-missing')`, or `{{ svg('heroicon-o-missing') }}` whenever the icon name is dynamic or should fall back to a placeholder.

## `Error::InvalidName` for an icon that exists in a subfolder

**Cause:** Icon lookup names use dots (`.`) for subfolders, not slashes (`/`), and reject empty segments, spaces, `..`, or non-ASCII characters.

**Fix:** Store the key with `/` inside `IconSet::from_static` (for example `"flags/be"`), and request it with `.` in Rust and Blade (`"brand-flags.be"` or `<x-brand-flags.be />`).

## `IconSet::from_static` returns `Error::NotFound` for an icon present in the slice

**Cause:** `IconSet::from_static` looks up keys with binary search and assumes the slice is sorted in ascending byte order.

**Fix:** Sort the `&[(&str, &str)]` entries by key (for example `"alert"` before `"flags/be"` before `"logo"`). Add a unit test checking `ICONS.windows(2).all(|w| w[0].0 < w[1].0)` for hand-maintained slices.

## `Error::InvalidSvg` when rendering a custom SVG

**Cause:** The renderer validates that custom SVG markup has a single balanced `<svg>` root and uses only its passive SVG element allowlist. `<script>`, `<style>`, `<foreignObject>`, non-XML declarations (`<!DOCTYPE>`), malformed tags, or nested markup inside `<title>` / `<desc>` are rejected.

**Fix:** Remove `<style>`, `<script>`, `<!DOCTYPE>`, editor metadata tags, and HTML inside `<title>`/`<desc>` from your source SVG (inline presentation attributes like `fill`, `stroke` and `class` directly on the SVG elements instead), then test every custom icon with `icons.icon(name)` in CI.

## `Error::InvalidAttribute` on an attribute name

**Cause:** Attribute names must start with an ASCII letter or `_`, contain only ASCII letters, digits, `_`, `:`, `.` and `-`, and must not start with `on` (case-insensitive) to block inline JavaScript event handlers.

**Fix:** Use Alpine/DOM attributes that do not start with `on` (for example `x-on:click` or `data-action`), or attach event listeners to the enclosing `<button>` element instead of the `<svg>`.

## `Error::Deferred` when using `defer`

**Cause:** PHP Blade Icons' `defer` attribute pushes icons into a Blade stack, which `oxblade-icons` does not implement. Any `defer` attribute value other than boolean `false` returns `Error::Deferred`.

**Fix:** Remove `defer` from `<x-icon>` / `@svg` calls (or pass `defer: false` when migrating config maps that carry a boolean flag).

## `IconsConfig` per-set overrides have no effect in Laravel

**Cause:** `IconsConfig::sets` is keyed by the set's **name** (such as `"heroicons"` or `"fontawesome-solid"`), not its **prefix** (`"heroicon"` or `"fas"`).

**Fix:** Use the set's `name()` as the map key in `IconsConfig::sets`. Also note that supplying `SetConfig::attributes = Some(...)` replaces that set's original attributes bag instead of merging into it.

## `ICONS_CLASS` or `ICONS_FALLBACK` environment variables are ignored

**Cause:** `IconsServiceProvider` only reads `ICONS_CLASS` and `ICONS_FALLBACK` when the application has not registered an explicit `IconsConfig`.

**Fix:** Either remove `config.set(IconsConfig { ... })` to use environment variables, or read the env values inside your `with_config` closure when building `IconsConfig`.

## Rendered `<svg>` contains duplicate `class` or `stroke-width` attributes

**Cause:** Matching PHP Blade Icons, attributes are injected at the start of every `<svg` opening tag without rewriting existing attributes inside the source SVG. Sets such as Tabler, Bootstrap Icons and Feather ship their own `class` or `stroke-width` attributes.

**Fix:** In HTML, browsers take the first attribute of a given name, which is the one `oxblade-icons` inserted. If you need valid standalone XML (for example for an XML parser or non-browser renderer), strip conflicting attributes from your own source SVG before registering it.

## Global and set default classes disappeared on one call

**Cause:** Passing `class` inside the `Attributes` bag (`Attributes::new().set("class", "w-4")`) bypasses global and set class joining, matching Blade Icons.

**Fix:** Pass additional classes through the second argument of `icons.svg(name, "w-4", attrs)` (or the `class` prop on `<x-icon>` / `@svg`) so global, set and call classes join together.

## Type mismatch at `blade::register` or missing Blade extensions in a Laravel app

**Cause:** The application and oxblade-icons use different minor versions of `oxblade` or
`oxblade-laravel`. Cargo can resolve both versions, but the environment builders and Blade extension
registries are not interchangeable.

**Fix:** With oxblade-icons 0.8, set the application's direct dependencies on `oxblade` and
`oxblade-laravel` to `"0.9"` and `laravel-rust` to `"0.7"`. Run `cargo tree -d` to look for duplicate versions.
If you're staying on an older oxblade-icons, pair 0.7 with `"0.8"`, 0.6 with `"0.7"`, 0.5 with `"0.6"`, 0.4 with `"0.5"`
(0.3 with `"0.4"`, 0.2 with `">=0.3.4, <0.4"`, 0.1 with 0.2).

## Next steps

- Review all four template forms in [Blade templates](blade.md).
- Check SVG and title trust rules in [Security](security.md).
- Browse tested integration patterns in the [Cookbook](cookbook.md).
