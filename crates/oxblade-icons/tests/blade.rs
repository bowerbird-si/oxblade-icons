//! Exercise the four template entry points on oxblade's published crate.
#![cfg(feature = "blade")]

use std::sync::Arc;

use oxblade::{engine::Environment, loader::MemoryLoader};
use oxblade_icons::{IconSet, Icons, blade};

#[test]
fn renders_helper_directive_and_components() -> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder()
        .set(IconSet::from_static(
            "demo",
            "demo",
            &[("dot", "<svg><path/></svg>")],
        ))
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    let result = env.render_str(
        concat!(
            "{{ svg('demo-dot', 'helper') }}|@svg('demo-dot', 'directive')|",
            "<x-icon name=\"demo-dot\" class=\"component\" />|",
            "<x-demo-dot class=\"prefix\" x-cloak />",
        ),
        Default::default(),
    )?;
    assert_eq!(
        result,
        concat!(
            "<svg class=\"helper\"><path/></svg>|<svg class=\"directive\"><path/></svg>|",
            "<svg class=\"component\"><path/></svg>|<svg x-cloak=\"1\" class=\"prefix\"><path/></svg>"
        )
    );
    Ok(())
}

#[test]
fn blade_html_values_use_text_rules_in_all_four_forms() -> Result<(), Box<dyn std::error::Error>> {
    use oxblade::value::{Value, ValueMap};

    let icons = Icons::builder()
        .set(IconSet::from_static(
            "demo",
            "demo",
            &[("dot", "<svg><path/></svg>")],
        ))
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    let templates = [
        "{{ svg('demo-dot', { title: LABEL, 'data-label': LABEL }) }}",
        "@svg('demo-dot', { title: LABEL, 'data-label': LABEL })",
        r#"<x-icon name="demo-dot" :title="LABEL" :data-label="LABEL" />"#,
        r#"<x-demo-dot :title="LABEL" :data-label="LABEL" />"#,
    ];

    let escaped_text = r"$0 \0 &lt;script&gt; &quot; &#039;";
    for (expression, value, attr_text, title_text) in [
        (
            "e(label)",
            Value::string(r#"$0 \0 <script> " '"#),
            escaped_text,
            escaped_text,
        ),
        (
            "label",
            Value::html(r#"$0 \0 <b> " '"#),
            r"$0 \0 <b> &quot; '",
            r"$0 \0 &lt;b&gt; &quot; '",
        ),
    ] {
        let expected = format!(
            r#"<svg title="{attr_text}" data-label="{attr_text}" role="img"><title>{title_text}</title><path/></svg>"#
        );
        for template in templates {
            let mut data = ValueMap::new();
            data.insert("label".into(), value.clone());
            let template = template.replace("LABEL", expression);
            let html = env.render_str(&template, data)?;
            // Exact output bounds the render and verifies the title contains only literal text.
            assert_eq!(html, expected, "{template}");
        }
    }
    Ok(())
}

#[test]
fn rejects_svg_as_a_reserved_block_closer() -> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder().build()?;
    let builder =
        Environment::builder(MemoryLoader::new()).block_directive_fn("custom", "svg", |_, _, _, _| Ok(()))?;
    let Err(error) = blade::register(builder, Arc::new(icons)) else {
        return Err("registering @svg as an inline directive should fail".into());
    };
    assert!(error.to_string().contains("@svg"), "{error}");
    Ok(())
}

#[test]
fn missing_prefix_component_does_not_use_fallback() -> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder()
        .set(IconSet::from_static("demo", "demo", &[("dot", "<svg/>")]).fallback("dot"))
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    assert!(env.render_str("<x-demo-missing />", Default::default()).is_err());
    assert_eq!(
        env.render_str("@svg('demo-missing')", Default::default())?,
        "<svg/>"
    );
    Ok(())
}

#[test]
fn prefix_component_reads_a_callback_set_once() -> Result<(), Box<dyn std::error::Error>> {
    use std::{
        borrow::Cow,
        sync::atomic::{AtomicUsize, Ordering},
    };
    let reads = Arc::new(AtomicUsize::new(0));
    let icons = Icons::builder()
        .set(
            IconSet::from_lookup("demo", "demo", {
                let reads = reads.clone();
                move |key| match key {
                    "dot" if reads.fetch_add(1, Ordering::SeqCst) == 0 => {
                        Some(Cow::Borrowed("<svg id=\"exact\"/>"))
                    }
                    "backup" => Some(Cow::Borrowed("<svg id=\"fallback\"/>")),
                    _ => None,
                }
            })
            .fallback("backup"),
        )
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    assert_eq!(
        env.render_str("<x-demo-dot />", Default::default())?,
        "<svg id=\"exact\"/>"
    );
    assert_eq!(reads.load(Ordering::SeqCst), 1);
    Ok(())
}

#[test]
fn rust_and_blade_choose_the_longest_registered_prefix() -> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder()
        .set(IconSet::from_static(
            "default",
            "",
            &[("brand-set-dot", "<svg id=\"default\"/>")],
        ))
        .set(IconSet::from_static(
            "brand",
            "brand",
            &[("set", "<svg id=\"bare\"/>"), ("set-dot", "<svg id=\"short\"/>")],
        ))
        .set(IconSet::from_static(
            "brand-set",
            "brand-set",
            &[("dot", "<svg id=\"exact\"/>")],
        ))
        .build()?;
    assert_eq!(icons.icon("brand-set-dot")?.to_html(), "<svg id=\"exact\"/>");
    assert_eq!(icons.icon("brand-set")?.to_html(), "<svg id=\"bare\"/>");
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    assert_eq!(
        env.render_str("<x-brand-set-dot />", Default::default())?,
        "<svg id=\"exact\"/>"
    );
    assert_eq!(
        env.render_str("<x-brand-set />", Default::default())?,
        "<svg id=\"bare\"/>"
    );
    Ok(())
}

#[test]
fn json_text_in_a_template_attribute_map_is_plain() -> Result<(), Box<dyn std::error::Error>> {
    use oxblade::value::{Value, ValueMap};
    let icons = Icons::builder()
        .set(IconSet::from_static(
            "demo",
            "demo",
            &[("dot", "<svg><circle/></svg>")],
        ))
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    let json = serde_json::json!({"title": "A < B", "data-active": true});
    let mut data = ValueMap::new();
    data.insert("attributes".into(), Value::Json(&json));
    assert_eq!(
        env.render_str("@svg('demo-dot', attributes)", data)?,
        "<svg title=\"A < B\" data-active=\"1\" role=\"img\"><title>A &lt; B</title><circle/></svg>"
    );
    Ok(())
}

#[test]
fn set_components_can_be_disabled_without_disabling_generic_component()
-> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder()
        .set(IconSet::from_static("demo", "demo", &[("dot", "<svg/>")]))
        .build()?;
    let env = blade::register_with(
        Environment::builder(MemoryLoader::new()),
        Arc::new(icons),
        &blade::Options::new()
            .set_components(false)
            .icon_component(Some("glyph")),
    )?
    .build();
    assert!(env.render_str("<x-demo-dot />", Default::default()).is_err());
    assert_eq!(
        env.render_str("<x-glyph name=\"demo-dot\" />", Default::default())?,
        "<svg/>"
    );
    assert_eq!(env.render_str("@svg('demo-dot')", Default::default())?, "<svg/>");
    Ok(())
}
