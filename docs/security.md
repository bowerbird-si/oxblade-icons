# Security

Understand what oxblade-icons checks on icon names, attributes and SVG sources, and what your application must enforce to inline SVGs safely.

## Trust boundary

`oxblade-icons` inlines trusted, application-owned SVG files into HTML responses. Neither `oxblade-icons` nor `oxblade` sanitizes SVG sources:

- **Trusted inputs (application-owned):** static SVG slices (`IconSet::from_static`), generated icon set crates from [oxblade-icon-sets](https://oss.bowerbird.si/oxblade-icon-sets/), embedded asset directories (`embedded_set`), custom lookup callbacks (`IconSet::from_lookup`), attribute names, and `Trusted(...)` values.
- **Untrusted inputs (may come from requests or user data):** icon names passed to `svg()`, `svg_with()`, `icon()`, or `<x-icon>`, and plain string attribute values (such as a user-supplied `aria-label` or `title`).

Never register a directory or lookup callback that serves user-uploaded or third-party SVGs unless you run a dedicated SVG sanitizer first. See the full [threat model](../design/threat-model.md) for the security rationale.

## What the renderer enforces

- **Icon name validation:** names must be non-empty ASCII segments (`A-Z`, `a-z`, `0-9`, `-`, `_`) separated by `.`. Slashes (`/`), `..`, empty segments, whitespace and non-ASCII characters are rejected with `Error::InvalidName` before any custom lookup callback runs.
- **Passive SVG subset:** before inserting attributes, the renderer strips a supported leading XML declaration, checks balanced tags with a single `<svg>` root, and enforces an allowlist of passive SVG elements (common shapes, groups, text, gradients and filters). It rejects `<script>`, `<style>`, `<foreignObject>`, malformed tags, and nested markup inside `<title>` or `<desc>` with `Error::InvalidSvg`. This check prevents accidental markup corruption during attribute injection; it does not sanitize SVG attributes or URLs such as `href` or `xlink:href`.
- **Attribute name checks:** names must start with an ASCII letter or `_` and contain only ASCII letters, digits, `_`, `:`, `.` and `-`. Any name starting with `on` (case-insensitive, such as `onclick` or `ONLOAD`) is rejected with `Error::InvalidAttribute`.
- **Plain value and title escaping:** double quotes in plain attribute values are encoded as `&quot;` so a value cannot close the surrounding HTML attribute. Plain string `title` values escape `<` and `>` inside `<title>...</title>` so they cannot inject child tags.
- **Prefix components fail closed on misses:** `<x-{prefix}-{icon} />` requires an exact icon match instead of silently rendering a fallback.

## What your application must still enforce

- **Keep attribute names under application control.** Never build attribute keys from request parameters.
- **Validate URL and CSS attribute values.** Escaping `"` stops attribute breakout, not `javascript:` URLs or untrusted `style` strings. If an attribute accepts a URL or CSS value, validate it in application code first.
- **Reserve `Trusted(...)` for constant or application-owned markup.** `Trusted` disables quote escaping in `Svg::attr` and tag escaping in `<title>` (and keeps PHP `preg_replace` `$0`/`\0` replacement behaviour in titles). Never wrap request data or database text in `Trusted`.
- **Mark template output as trusted HTML only when you wrote it.** In oxblade templates, ordinary string expressions arrive as plain text; values explicitly marked as trusted HTML by the template engine arrive as `Trusted`.

## Reporting a vulnerability

Report security issues privately through GitHub's private vulnerability reporting workflow described in [SECURITY.md](../SECURITY.md). Do not open a public issue for an undisclosed vulnerability.
