//! Core renderer tests.
use oxblade_icons::{Attributes, Error, IconSet, Icons, Trusted};

static DEFAULT: &[(&str, &str)] = &[
    ("default-icon", "<svg><path/></svg>"),
    ("foreign-flag", "<svg><path d=\"x\"/></svg>"),
];
static DEMO: &[(&str, &str)] = &[
    (
        "dot",
        " \n<?xml version=\"1.0\"?> \n<svg stroke-width=\"2\"><svg/></svg>\n ",
    ),
    ("flags/be", "<svg><path d=\"be\"/></svg>"),
];

fn registry() -> oxblade_icons::Result<Icons> {
    Icons::builder()
        .set(IconSet::from_static("default", "local", DEFAULT).class("default"))
        .set(
            IconSet::from_static("demo", "demo", DEMO)
                .class("set")
                .attributes(Attributes::new().set("z", 2).set("height", 2).flag("set-flag"))
                .fallback("flags.be"),
        )
        .class(" base ")
        .attributes(Attributes::new().set("z", 1).flag("global-flag"))
        .fallback("default-icon")
        .build()
}

#[test]
fn factory_keeps_order_and_replaces_every_svg() -> oxblade_icons::Result<()> {
    let output = registry()?.svg(
        "demo-dot",
        "ico",
        Attributes::new()
            .set("z", 3)
            .set("stroke-width", "1.5")
            .flag("x-cloak"),
    )?;
    // The string replacement also inserts attributes before the slash of a nested self-closing svg.
    assert_eq!(
        output.to_html(),
        concat!(
            "<svg z=\"3\" global-flag height=\"2\" set-flag stroke-width=\"1.5\" x-cloak class=\"base  set ico\" ",
            "stroke-width=\"2\"><svg z=\"3\" global-flag height=\"2\" set-flag stroke-width=\"1.5\" x-cloak ",
            "class=\"base  set ico\"/></svg>"
        )
    );
    Ok(())
}

#[test]
fn explicit_class_and_boolean_coercion() -> oxblade_icons::Result<()> {
    let svg = registry()?.svg_with(
        "demo-flags.be",
        Attributes::new()
            .set("class", "verbatim")
            .set("hidden", true)
            .set("data-b", false),
    )?;
    assert_eq!(
        svg.to_html(),
        "<svg z=\"2\" global-flag height=\"2\" set-flag class=\"verbatim\" hidden=\"1\" data-b=\"\"><path d=\"be\"/></svg>"
    );
    Ok(())
}

#[test]
fn resolves_subfolders_and_defaults_without_confusing_fallbacks() -> oxblade_icons::Result<()> {
    let icons = registry()?;
    assert!(icons.has("demo-flags.be"));
    assert!(icons.has("foreign-flag"));
    assert!(!icons.has("demo-missing"));
    assert_eq!(icons.icon("demo-missing")?.name(), "flags.be");
    assert_eq!(icons.icon("unknown-missing")?.name(), "default-icon");
    assert!(
        icons
            .icon("unknown-missing")?
            .to_html()
            .contains("class=\"base  default\""),
        "global fallback should start over with the new set defaults"
    );
    assert!(matches!(icons.icon("demo-..private"), Err(Error::InvalidName(_))));
    assert!(matches!(icons.icon("demo-foo/bar"), Err(Error::InvalidName(_))));
    Ok(())
}

#[test]
fn title_escapes_text_and_trusted_title_preserves_php_bytes() -> oxblade_icons::Result<()> {
    let icons = registry()?;
    let svg = icons.svg_with("default-icon", Attributes::new().set("title", "A <b> & B \""))?;
    let before = svg.to_html();
    assert!(before.contains("title=\"A <b> & B &quot;\""));
    assert!(before.contains("role=\"img\"><title>A &lt;b&gt; & B &quot;</title>"));
    assert_eq!(before, svg.to_html());
    let trusted = icons.svg_with("default-icon", Attributes::new().set("title", Trusted("A <b>")))?;
    assert!(trusted.to_html().contains("<title>A <b></title>"));
    let trusted = icons.svg_with("default-icon", Attributes::new().set("title", Trusted("$0")))?;
    assert!(trusted.to_html().contains("<title><svg z="));
    Ok(())
}

#[test]
fn fluent_escaping_and_key_validation() -> oxblade_icons::Result<()> {
    let icons = registry()?;
    let svg = icons
        .icon("default-icon")?
        .attr("data-x", "<&\"")?
        .flag("x-cloak")?;
    assert!(svg.to_html().contains("data-x=\"<&&quot;\" x-cloak"));
    let raw = icons.icon("default-icon")?.attr("data-x", Trusted("a\"b"))?;
    assert!(raw.to_html().contains("data-x=\"a\"b\""));
    assert!(matches!(
        icons.icon("default-icon")?.attr("ONload", "x"),
        Err(Error::InvalidAttribute(_))
    ));
    assert!(matches!(
        icons.svg_with("default-icon", Attributes::new().flag("x y")),
        Err(Error::InvalidAttribute(_))
    ));
    Ok(())
}

#[test]
fn matches_pinned_php_factory() -> Result<(), Box<dyn std::error::Error>> {
    let source: serde_json::Value =
        serde_json::from_str(include_str!("../../../conformance/cases/factory.json"))?;
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../conformance/fixtures/factory.json"))?;
    let cases = source["cases"].as_array().ok_or("missing cases")?;
    let expected = fixture["cases"].as_array().ok_or("missing fixture outputs")?;
    assert_eq!(cases.len(), expected.len());
    let build = || {
        Icons::builder()
            .set(IconSet::from_static("default", "local", DEFAULT).class("default"))
            .set(
                IconSet::from_static("demo", "demo", DEMO)
                    .class("set")
                    .attributes(Attributes::new().set("z", 2).set("height", 2).flag("set-flag"))
                    .fallback("flags.be"),
            )
            .class(" base ")
            .attributes(Attributes::new().set("z", 1).flag("global-flag"))
    };
    for (case, expected) in cases.iter().zip(expected) {
        assert_eq!(case["id"], expected["id"]);
        let trusted = case["trusted"].as_bool().unwrap_or(false);
        let icons = if case["global_fallback"].as_bool() == Some(false) {
            build().build()?
        } else {
            build().fallback("default-icon").build()?
        };
        let mut attrs = Attributes::new();
        if let Some(entries) = case["attrs"].as_array() {
            for entry in entries {
                attrs = if let Some(flag) = entry.as_str() {
                    attrs.flag(flag)
                } else {
                    attrs.set(
                        entry[0].as_str().ok_or("missing attribute key")?,
                        fixture_value(&entry[1], trusted)?,
                    )
                };
            }
        }
        let result = icons.svg(
            case["name"].as_str().ok_or("missing name")?,
            case["class"].as_str().unwrap_or(""),
            attrs,
        );
        let mut svg = match result {
            Ok(svg) => svg,
            Err(Error::NotFound(_)) => {
                assert_eq!(expected["out"]["error"], "not-found");
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        if let Some(fluent) = case["fluent"].as_array() {
            for call in fluent {
                svg = if let Some(flag) = call.as_str() {
                    svg.flag(&kebab(flag))?
                } else {
                    svg.attr(
                        &kebab(call[0].as_str().ok_or("missing method name")?),
                        fixture_value(&call[1], trusted)?,
                    )?
                };
            }
        }
        assert_eq!(
            svg.to_html(),
            expected["out"].as_str().ok_or("missing SVG output")?,
            "{}",
            case["id"]
        );
    }
    Ok(())
}

fn fixture_value(value: &serde_json::Value, trusted: bool) -> Result<oxblade_icons::AttrValue, &'static str> {
    Ok(match value {
        serde_json::Value::String(text) if trusted => Trusted(text.clone()).into(),
        serde_json::Value::String(text) => text.clone().into(),
        serde_json::Value::Bool(value) => (*value).into(),
        serde_json::Value::Number(value) => value.to_string().into(),
        _ => return Err("unhandled fixture attribute"),
    })
}

fn kebab(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

#[test]
fn attributes_and_titles_only_enter_actual_svg_elements() -> oxblade_icons::Result<()> {
    static ICON: &str = concat!(
        "<svg data-existing=\"a > b\">",
        "<!-- example <svg> -->",
        "<![CDATA[text <svg>]]>",
        "<svg/>",
        "</svg>",
    );
    static SVG: &[(&str, &str)] = &[("dot", ICON)];
    let icons = Icons::builder()
        .set(IconSet::from_static("shape", "shape", SVG))
        .build()?;
    let svg = icons.svg_with("shape-dot", Attributes::new().set("title", "A < B"))?;
    assert_eq!(
        svg.to_html(),
        concat!(
            "<svg title=\"A < B\" role=\"img\" data-existing=\"a > b\"><title>A &lt; B</title>",
            "<!-- example <svg> -->",
            "<![CDATA[text <svg>]]>",
            "<svg title=\"A < B\" role=\"img\"><title>A &lt; B</title></svg>",
            "</svg>",
        )
    );
    Ok(())
}

#[test]
fn rejects_sources_with_html_integration_points() -> oxblade_icons::Result<()> {
    static ICONS: &[(&str, &str)] = &[
        ("desc", "<svg><desc><g/></desc></svg>"),
        ("foreign", "<svg><foreignObject/></svg>"),
        ("title", "<svg><title><g/></title></svg>"),
    ];
    let icons = Icons::builder()
        .set(IconSet::from_static("shape", "shape", ICONS))
        .build()?;
    for name in ["shape-desc", "shape-foreign", "shape-title"] {
        assert!(matches!(
            icons.svg_with(name, Attributes::new().set("title", "A < B")),
            Err(Error::InvalidSvg(_))
        ));
    }
    Ok(())
}

#[test]
fn enumerates_registered_sets() -> oxblade_icons::Result<()> {
    static FIRST: &[(&str, &str)] = &[("dot", "<svg/>")];
    static SECOND: &[(&str, &str)] = &[("pin", "<svg/>")];
    let icons = Icons::builder()
        .set(IconSet::from_static("alpha", "a", FIRST))
        .set(IconSet::from_static("beta", "b", SECOND))
        .build()?;
    let summary: Vec<(&str, &str)> = icons.sets().map(|set| (set.name(), set.prefix())).collect();
    assert_eq!(summary, vec![("alpha", "a"), ("beta", "b")]);
    Ok(())
}
