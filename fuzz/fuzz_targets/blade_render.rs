#![no_main]

use std::sync::{Arc, OnceLock};

use libfuzzer_sys::fuzz_target;
use oxblade::{
    engine::Environment,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_icons::{IconSet, Icons, blade};

static ENV: OnceLock<Environment<MemoryLoader>> = OnceLock::new();

fn environment() -> &'static Environment<MemoryLoader> {
    ENV.get_or_init(|| {
        let icons = Icons::builder()
            .set(IconSet::from_static(
                "default",
                "",
                &[("dot", "<svg><rect/></svg>")],
            ))
            .set(
                IconSet::from_static(
                    "demo",
                    "demo",
                    &[
                        ("dot", "<svg><path/></svg>"),
                        ("self", "<svg viewBox=\"0 0 16 16\"/>"),
                        ("sub/dot", "<svg><circle/></svg>"),
                    ],
                )
                .fallback("dot"),
            )
            .build()
            .expect("static fuzz registry always builds");

        let loader = MemoryLoader::new()
            .view(
                "helper_plain",
                "{{ svg(name, class, { title: label, 'data-label': val }) }}",
            )
            .view(
                "helper_escaped",
                "{{ svg('demo-dot', e(class), { title: e(label), 'data-label': e(val) }) }}",
            )
            .view("helper_map", "{{ svg(name, attrs) }}")
            .view(
                "directive_plain",
                "@svg(name, class, { title: label, 'data-label': val })",
            )
            .view(
                "directive_escaped",
                "@svg('demo-dot', e(class), { title: e(label), 'data-label': e(val) })",
            )
            .view("directive_map", "@svg(name, attrs)")
            .view(
                "component_plain",
                r#"<x-icon :name="name" :class="class" :title="label" :data-label="val" />"#,
            )
            .view(
                "component_escaped",
                r#"<x-icon name="demo-dot" :class="e(class)" :title="e(label)" :data-label="e(val)" />"#,
            )
            .view(
                "component_interp",
                r#"<x-icon name="demo-dot" class="{{ class }}" title="{{ label }}" data-label="{{ val }}" />"#,
            )
            .view(
                "prefix_plain",
                r#"<x-demo-dot :class="class" :title="label" :data-label="val" />"#,
            )
            .view(
                "prefix_escaped",
                r#"<x-demo-dot :class="e(class)" :title="e(label)" :data-label="e(val)" />"#,
            )
            .view(
                "prefix_interp",
                r#"<x-demo-dot class="{{ class }}" title="{{ label }}" data-label="{{ val }}" />"#,
            );

        blade::register(Environment::builder(loader), Arc::new(icons))
            .expect("blade::register succeeds on static fuzz environment")
            .build()
    })
}

fn is_event_handler_attr(name: &str) -> bool {
    name.as_bytes()
        .get(..2)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"on"))
}

fn assert_safe_blade_svg(
    rendered: &str,
    input_len: usize,
    allowed_attrs: Option<&[&str]>,
    require_no_script_anywhere: bool,
) {
    // Bounded output prevents quadratic/exponential $0 or \0 backreference amplification.
    let bound = 32 * input_len + 1024;
    assert!(
        rendered.len() <= bound,
        "output len {} exceeded bound {} (possible amplification): {:?}",
        rendered.len(),
        bound,
        &rendered[..rendered.len().min(200)]
    );

    if require_no_script_anywhere {
        assert!(
            !rendered.to_ascii_lowercase().contains("<script"),
            "raw <script found in escaped render: {rendered:?}"
        );
    }

    assert!(
        rendered.starts_with("<svg"),
        "rendered output must start with <svg: {rendered:?}"
    );

    // Parse the <svg ...> opening tag to verify zero attribute breakout.
    let bytes = rendered.as_bytes();
    let mut i = 4;
    let mut opening_end = None;
    let mut has_title_attr = false;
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
            "event-handler attribute leaked: {attr_name:?}"
        );
        if let Some(allowed) = allowed_attrs {
            assert!(
                allowed.contains(&attr_name),
                "unexpected attribute {attr_name:?} (possible attribute breakout) in {rendered:?}"
            );
        }
        if attr_name == "title" {
            has_title_attr = true;
        }
        if bytes.get(i) == Some(&b'=') {
            i += 1;
            assert_eq!(
                bytes.get(i),
                Some(&b'"'),
                "attribute {attr_name:?} must be double-quoted"
            );
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            assert_eq!(
                bytes.get(i),
                Some(&b'"'),
                "unterminated attribute value for {attr_name:?}"
            );
            i += 1;
        }
    }

    let after_open = &rendered[opening_end.expect("missing <svg> opening end")..];
    let tail = if has_title_attr {
        let rest = after_open
            .strip_prefix("<title>")
            .expect("expected <title> immediately after opening tag");
        let (title_body, tail) = rest.split_once("</title>").expect("missing closing </title>");
        assert!(
            !title_body.contains('<') && !title_body.contains('>'),
            "raw angle bracket inside <title>: {title_body:?}"
        );
        tail
    } else {
        after_open
    };

    assert!(
        matches!(
            tail,
            "" | "</svg>" | "<path/></svg>" | "<circle/></svg>" | "<rect/></svg>"
        ),
        "unexpected trailing markup outside static icon body: {tail:?}"
    );
}

fuzz_target!(|bytes: &[u8]| {
    let Ok(input) = std::str::from_utf8(bytes) else {
        return;
    };
    let mut parts = input.splitn(5, '\n');
    let name = parts.next().unwrap_or("");
    let class = parts.next().unwrap_or("");
    let attr_key = parts.next().unwrap_or("");
    let val = parts.next().unwrap_or("");
    let label = parts.next().unwrap_or("");

    let env = environment();
    let input_len = input.len();
    const FIXED_ATTRS: &[&str] = &["class", "title", "data-label", "role", "viewBox"];

    // 1. Ordinary request data (Value::Str) across all four Blade forms.
    for view in [
        "helper_plain",
        "directive_plain",
        "component_plain",
        "prefix_plain",
    ] {
        let mut data = ValueMap::new();
        data.insert("name".into(), Value::string(name));
        data.insert("class".into(), Value::string(class));
        data.insert("label".into(), Value::string(label));
        data.insert("val".into(), Value::string(val));
        if let Ok(rendered) = env.render(view, data) {
            assert_safe_blade_svg(&rendered, input_len, Some(FIXED_ATTRS), false);
        }
    }

    // 2. Engine-marked HTML (Value::Html) must follow plain text rules, never Trusted.
    for view in [
        "helper_plain",
        "directive_plain",
        "component_plain",
        "prefix_plain",
    ] {
        let mut data = ValueMap::new();
        data.insert("name".into(), Value::html(name));
        data.insert("class".into(), Value::html(class));
        data.insert("label".into(), Value::html(label));
        data.insert("val".into(), Value::html(val));
        if let Ok(rendered) = env.render(view, data) {
            assert_safe_blade_svg(&rendered, input_len, Some(FIXED_ATTRS), false);
        }
    }

    // 3. Engine-escaped HTML via e(...) and {{ ... }} interpolation across all four forms.
    for view in [
        "helper_escaped",
        "directive_escaped",
        "component_escaped",
        "component_interp",
        "prefix_escaped",
        "prefix_interp",
    ] {
        let mut data = ValueMap::new();
        data.insert("class".into(), Value::string(class));
        data.insert("label".into(), Value::string(label));
        data.insert("val".into(), Value::string(val));
        if let Ok(rendered) = env.render(view, data) {
            assert_safe_blade_svg(&rendered, input_len, Some(FIXED_ATTRS), true);
        }
    }

    // 4. Dynamic attribute maps (including integer keys / bare flags, HTML values, bools).
    for html_mode in [false, true] {
        let mut attrs = ValueMap::new();
        attrs.insert(
            "title".into(),
            if html_mode {
                Value::html(label)
            } else {
                Value::string(label)
            },
        );
        attrs.insert(
            attr_key.to_owned(),
            if html_mode {
                Value::html(val)
            } else {
                Value::string(val)
            },
        );
        for view in ["helper_map", "directive_map"] {
            let mut data = ValueMap::new();
            data.insert("name".into(), Value::string(name));
            data.insert("attrs".into(), Value::Map(attrs.clone()));
            let result = env.render(view, data);
            if is_event_handler_attr(attr_key) {
                assert!(
                    result.is_err(),
                    "event-handler key {attr_key:?} in attribute map must fail"
                );
            }
            if let Ok(rendered) = result {
                assert_safe_blade_svg(&rendered, input_len, None, false);
            }
        }
    }
});
