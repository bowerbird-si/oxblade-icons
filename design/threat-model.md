# SVG rendering threat model

The renderer takes application-owned SVGs and returns markup to inline in an HTML response.
Neither Rust nor Blade sanitizes these SVGs. Static sources, embedded directories, their
filesystem deployment, and custom callbacks are inside the application's trust boundary.
The generated packages admit only pinned, verified SVG assets and reject markup outside the
data subset they ship. The renderer also validates tag balance and restricts all inputs to a
passive SVG element subset before inserting attributes. It rejects HTML integration points
such as `foreignObject` and disallows markup inside `title` and `desc`. Do not register
third-party uploads or user-controlled directories. This validation is not a general SVG
sanitizer.

## Lookup names

A caller may pass an untrusted icon name or a plain label. Lookup names are non-empty
ASCII components separated by dots. Dots become subfolders, and supplied slashes, empty
segments, and traversal are rejected before invoking custom lookup code. Prefix components
resolve exact membership rather than silently rendering a fallback.

## Input trust levels

Attribute keys and values cross four distinct trust levels:

- **Template authorship (trusted template source):** Blade template files and the static
  attribute names written in `svg()`, `@svg`, `<x-icon>`, and `<x-{prefix}-{icon}>` tags
  are inside the application's trust boundary. Attribute keys must still pass validation
  (ASCII letter or `_` start, no whitespace or quotes, and no `on*` event-handler names).
- **Ordinary request data (`oxblade::value::Value::Str` and plain Rust strings):** request
  or database text passed as an icon name, class, attribute value, or `title`. It enters the
  renderer as `AttrValue::Text`. Double quotes are encoded as `&quot;` so a value cannot
  close the quoted SVG attribute, `<` and `>` are encoded as `&lt;` and `&gt;` inside
  `<title>...</title>`, and PHP replacement references (`$0`, `\0`, `${0}`) are not
  expanded.
- **Engine-escaped HTML (`e(...)`, `oxblade::value::Value::Html`, and `AttributeValue::Html`):**
  values tagged as HTML by `oxblade`, including the output of `e(...)` and interpolated
  component attributes, are converted to `AttrValue::Text`, not `AttrValue::Trusted`. They
  use the same plain-text attribute and `<title>` escaping rules and never opt in to raw
  title markup or replacement expansion.
- **Explicit Rust `oxblade_icons::Trusted` opt-in:** `Trusted(...)` is reachable only from
  Rust code, never from Blade templates. It opts out of fluent quote escaping in `Svg::attr`,
  skips `<` and `>` escaping in `<title>...</title>`, and preserves PHP's `preg_replace`
  backreference expansion for titles. Only use `Trusted(...)` for intentional,
  application-owned markup; never wrap request data or database text.

Use application-selected attribute keys and values appropriate to their HTML context. CSS
or URL attributes such as `style`, `href`, or `xlink:href` still require an
application-level policy because quote escaping alone does not validate URL schemes or CSS
declarations.

## Known deviations from PHP

Known deviations from PHP prevent accidental markup insertion or recursion. The Rust
renderer is pure, validates fallback targets, escapes markup in plain titles and quotes in
plain fluent values, rejects event-handler attribute names, and does not implement deferred
stack output.

## Fuzzing

Two `libFuzzer` targets live under `fuzz/fuzz_targets/` with representative seed corpora
committed under `fuzz/corpus/`:

- `lookup_and_render` (`fuzz/corpus/lookup_and_render/`, 8 seeds): fuzzes icon lookup names,
  classes, attribute keys and values, `title` strings (including `$0`, `\0`, `${0}`, quotes,
  angle brackets, and control characters), fluent `Svg::attr` and `Svg::flag`, and varied
  SVG sources via a callback set. Asserts invalid-name and `on*` rejection, repeatability,
  bounded output size, quoted attribute integrity, and escaped `<title>` text.
- `blade_render` (`fuzz/corpus/blade_render/`, 8 seeds): fuzzes the `blade` feature across
  `svg()`, `@svg`, `<x-icon>`, and `<x-{prefix}-{icon}>` with `Value::Str`, `Value::Html`,
  `e(...)`, interpolated attributes, and dynamic attribute maps. Asserts bounded output size
  (no `$0` or `\0` amplification), zero attribute breakout, `on*` rejection, escaped
  `<title>` content, and no raw `<script` in escaped template output.

Recorded run on 2026-12-06 against candidate commit `381d2becb383b75d34efcc8b23fdc364cf3e6140`
(`crates/oxblade-icons` tree `cd608723a20722692c41c77344d7bad16d279a89`,
`rustc 1.102.0-nightly (5f4effd57 2026-11-13)`, `cargo-fuzz 0.13.2`, `-max_total_time=15`
per target):

| Target | Seeds | Duration | Executions | Coverage / features | Crashes |
| --- | --- | --- | --- | --- | --- |
| `lookup_and_render` | 8 | 16 s | 41,504 | 1,157 / 2,591 | 0 |
| `blade_render` | 8 | 16 s | 2,620 | 3,296 / 4,871 | 0 |
