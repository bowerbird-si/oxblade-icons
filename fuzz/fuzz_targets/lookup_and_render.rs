#![no_main]

use std::borrow::Cow;

use libfuzzer_sys::fuzz_target;
use oxblade_icons::{Attributes, IconSet, Icons};

const STATIC_DEFAULT: &[(&str, &str)] = &[
    ("dot", "<svg><circle/></svg>"),
    ("self", "<svg viewBox=\"0 0 16 16\"/>"),
    ("xml", "<?xml version=\"1.0\"?><svg><path d=\"M0 0\"/></svg>"),
];

const STATIC_DEMO: &[(&str, &str)] = &[("dot", "<svg><path/></svg>"), ("sub/dot", "<svg><rect/></svg>")];

fn is_invalid_icon_name(name: &str) -> bool {
    name.is_empty()
        || name.split('.').any(|part| {
            part.is_empty()
                || !part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
}

fn is_event_handler_attr(name: &str) -> bool {
    name.as_bytes()
        .get(..2)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"on"))
}

fn assert_opening_and_title_safe(rendered: &str, expected_body: &str, has_title: bool) {
    assert!(
        rendered.starts_with("<svg"),
        "rendered output must start with <svg: {rendered:?}"
    );
    let bytes = rendered.as_bytes();
    let mut i = 4;
    let mut opening_end = None;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            panic!("unterminated <svg> opening tag: {rendered:?}");
        }
        if bytes[i] == b'>' {
            opening_end = Some(i + 1);
            break;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'>') {
            opening_end = Some(i + 2);
            break;
        }
        let name_start = i;
        assert!(
            bytes[i].is_ascii_alphabetic() || bytes[i] == b'_',
            "unexpected attribute start in {rendered:?} at {i}"
        );
        i += 1;
        while i < bytes.len()
            && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b':' | b'.' | b'-'))
        {
            i += 1;
        }
        let attr_name = &rendered[name_start..i];
        assert!(
            !is_event_handler_attr(attr_name),
            "event-handler attribute leaked: {attr_name:?} in {rendered:?}"
        );
        if bytes.get(i) == Some(&b'=') {
            i += 1;
            assert_eq!(
                bytes.get(i),
                Some(&b'"'),
                "attribute {attr_name:?} must be double-quoted in {rendered:?}"
            );
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            assert_eq!(
                bytes.get(i),
                Some(&b'"'),
                "unterminated attribute quote for {attr_name:?} in {rendered:?}"
            );
            i += 1;
        }
    }
    let after_open = &rendered[opening_end.expect("missing <svg> opening end")..];
    if has_title {
        let Some(rest) = after_open.strip_prefix("<title>") else {
            panic!("expected <title> immediately after opening tag: {rendered:?}");
        };
        let Some((title_body, tail)) = rest.split_once("</title>") else {
            panic!("missing </title> in {rendered:?}");
        };
        assert!(
            !title_body.contains('<') && !title_body.contains('>'),
            "raw angle bracket inside <title>: {title_body:?}"
        );
        assert_eq!(tail, expected_body, "unexpected markup after </title>");
    } else {
        assert_eq!(after_open, expected_body, "unexpected SVG body");
    }
}

fuzz_target!(|bytes: &[u8]| {
    let Ok(input) = std::str::from_utf8(bytes) else {
        return;
    };
    let mut parts = input.splitn(6, '\n');
    let name = parts.next().unwrap_or("");
    let class = parts.next().unwrap_or("");
    let attr_key = parts.next().unwrap_or("");
    let attr_val = parts.next().unwrap_or("");
    let title = parts.next().unwrap_or("");
    let svg_body = parts.next().unwrap_or("<svg><circle/></svg>");

    let owned_svg = svg_body.to_owned();
    let registry = Icons::builder()
        .set(IconSet::from_static("default", "", STATIC_DEFAULT))
        .set(IconSet::from_static("demo", "demo", STATIC_DEMO).fallback("dot"))
        .set(IconSet::from_lookup("dyn", "dyn", move |key| {
            (key == "custom").then(|| Cow::Owned(owned_svg.clone()))
        }))
        .fallback("dot")
        .build()
        .expect("static fuzz registry always builds");

    // 1. Lookup with arbitrary name, class, attribute key/value, and title.
    let attrs = Attributes::new().set(attr_key, attr_val).set("title", title);
    let result = registry.svg(name, class, attrs);
    if is_invalid_icon_name(name) || is_event_handler_attr(attr_key) {
        assert!(
            result.is_err(),
            "invalid name {name:?} or event-handler key {attr_key:?} must fail"
        );
    }
    if let Ok(svg) = result {
        let rendered = svg.to_html();
        assert_eq!(rendered, svg.to_html());
        let svg_count = svg.contents().matches("<svg").count().max(1);
        let bound = svg.contents().len()
            + svg_count * (6 * (class.len() + attr_val.len()) + 12 * title.len() + attr_key.len() + 256);
        assert!(
            rendered.len() <= bound,
            "output len {} exceeded bound {}",
            rendered.len(),
            bound
        );
    }

    // 2. Guaranteed rendering against a known-good static icon with fuzzed class/value/title.
    if let Ok(svg) = registry.svg(
        "dot",
        class,
        Attributes::new().set("data-val", attr_val).set("title", title),
    ) {
        let rendered = svg.to_html();
        assert_eq!(rendered, svg.to_html());
        let bound = 6 * (class.len() + attr_val.len()) + 12 * title.len() + 256;
        assert!(rendered.len() <= bound);
        assert_opening_and_title_safe(&rendered, "<circle/></svg>", true);
    }

    // 3. Fluent attr() and flag() checks on a static icon.
    if let Ok(base) = registry.icon("self") {
        let fluent = base.clone().attr(attr_key, attr_val);
        if is_event_handler_attr(attr_key) {
            assert!(fluent.is_err(), "fluent event-handler key must fail");
        }
        if let Ok(svg) = fluent {
            let rendered = svg.to_html();
            assert_eq!(rendered, svg.to_html());
            let has_title = attr_key == "title";
            let expected_body = if has_title { "</svg>" } else { "" };
            assert_opening_and_title_safe(&rendered, expected_body, has_title);
        }

        let flagged = base.flag(attr_key);
        if is_event_handler_attr(attr_key) {
            assert!(flagged.is_err(), "flag event-handler key must fail");
        }
        if let Ok(svg) = flagged {
            let rendered = svg.to_html();
            assert_eq!(rendered, svg.to_html());
            assert_opening_and_title_safe(&rendered, "", false);
        }
    }

    // 4. Arbitrary SVG source validation and rendering via callback lookup.
    if let Ok(svg) = registry.svg(
        "dyn-custom",
        class,
        Attributes::new().set("data-val", attr_val).set("title", title),
    ) {
        let rendered = svg.to_html();
        assert_eq!(rendered, svg.to_html());
        let svg_count = svg.contents().matches("<svg").count().max(1);
        let bound =
            svg.contents().len() + svg_count * (6 * (class.len() + attr_val.len()) + 12 * title.len() + 256);
        assert!(
            rendered.len() <= bound,
            "arbitrary SVG output len {} exceeded bound {}",
            rendered.len(),
            bound
        );
    }
});
