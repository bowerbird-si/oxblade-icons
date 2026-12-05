# SVG rendering threat model

The renderer takes application-owned SVGs and returns markup to inline in an HTML response.
Neither Rust nor Blade sanitizes these SVGs. Static sources, embedded directories, their
filesystem deployment, and custom callbacks are inside the application's trust boundary.
The generated packages admit only pinned, verified SVG assets and reject markup outside the
data subset they ship. The renderer also validates tag balance and restricts all inputs to a
passive SVG element subset before inserting attributes. It rejects HTML integration points
such as foreignObject and disallows markup inside title and desc. Do not register third-party
uploads or user-controlled directories. This validation is not a general SVG sanitizer.

A caller may pass an untrusted icon name or a plain label. Lookup names are non-empty
ASCII components separated by dots. Dots become subfolders, and supplied slashes, empty
segments, and traversal are rejected before invoking custom lookup code. Prefix components
resolve exact membership rather than silently rendering a fallback.

Use application-selected attribute keys and values appropriate to their HTML context.
Attribute names reject whitespace, quoting characters and event-handler names. A plain value
cannot close the quoted SVG attribute. A plain title cannot create a new tag. CSS or URL
attributes still require an application-level policy, and a raw trusted value opts out of
fluent escaping and title text escaping. Only use that path for intentional trusted markup.
Blade data enters as plain text unless the engine marks it HTML explicitly.

Known deviations from PHP prevent accidental markup insertion or recursion. The Rust
renderer is pure, validates fallback targets, escapes markup in plain titles and quotes in
plain fluent values, and does not implement deferred stack output.
