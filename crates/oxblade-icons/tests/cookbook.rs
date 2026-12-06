//! Exercise the cookbook recipes in docs/cookbook.md against the real public API.

use oxblade_icons::{Attributes, Error, IconSet, Icons, Notice};

#[test]
fn cookbook_accessible_buttons_and_badges() -> oxblade_icons::Result<()> {
    static UI: &[(&str, &str)] = &[
        (
            "check",
            "<svg viewBox=\"0 0 24 24\"><path d=\"M5 13l4 4L19 7\"/></svg>",
        ),
        ("trash", "<svg viewBox=\"0 0 24 24\"><path d=\"M3 6h18\"/></svg>"),
    ];

    let icons = Icons::builder()
        .attributes(Attributes::new().set("focusable", "false"))
        .set(IconSet::from_static("ui", "ui", UI))
        .build()?;

    let decorative = icons
        .svg("ui-trash", "size-4", Attributes::new().decorative())?
        .to_html();
    assert!(decorative.contains("aria-hidden=\"true\""));
    assert!(decorative.contains("focusable=\"false\""));
    assert!(decorative.contains("class=\"size-4\""));

    let status = icons
        .svg(
            "ui-check",
            "size-4 text-green-600",
            Attributes::new().label("Verified"),
        )?
        .to_html();
    assert!(status.contains("role=\"img\""));
    assert!(status.contains("aria-label=\"Verified\""));
    assert!(status.contains("class=\"size-4 text-green-600\""));
    Ok(())
}

#[cfg(feature = "blade")]
#[test]
fn cookbook_blade_icon_button_component() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::Arc;

    use oxblade::{engine::Environment, loader::MemoryLoader};
    use oxblade_icons::blade;

    static UI: &[(&str, &str)] = &[("trash", "<svg viewBox=\"0 0 24 24\"><path d=\"M3 6h18\"/></svg>")];
    let icons = Icons::builder()
        .set(IconSet::from_static("ui", "ui", UI))
        .build()?;

    let loader = MemoryLoader::new()
        .view(
            "components.icon-button",
            "@props(icon: String, label: String, icon_only: bool = false)\n\
             <button type=\"button\"@if (icon_only) aria-label=\"{{ label }}\"@endif {{ attributes.class(['inline-flex items-center gap-2']) }}>\n\
             <x-icon :name=\"icon\" class=\"size-4\" aria-hidden=\"true\" focusable=\"false\" />\n\
             @if (!icon_only)<span>{{ label }}</span>@endif\n\
             </button>",
        )
        .view(
            "page",
            "<x-icon-button icon=\"ui-trash\" label=\"Delete item\" />\n\
             <x-icon-button icon=\"ui-trash\" label=\"Delete item\" :icon_only=\"true\" />",
        );

    let env = blade::register(Environment::builder(loader), Arc::new(icons))?.build();
    let html = env.render_json("page", &serde_json::json!({}))?;
    assert!(html.contains("<span>Delete item</span>"));
    assert!(html.contains("aria-label=\"Delete item\""));
    assert!(html.contains("aria-hidden=\"true\""));
    Ok(())
}

#[test]
fn cookbook_brand_svgs_with_subfolders_and_notice() -> oxblade_icons::Result<()> {
    static BRAND: &[(&str, &str)] = &[
        (
            "flags/be",
            "<svg viewBox=\"0 0 3 2\"><rect width=\"1\" height=\"2\"/></svg>",
        ),
        (
            "flags/nl",
            "<svg viewBox=\"0 0 3 2\"><rect width=\"3\" height=\"1\"/></svg>",
        ),
        (
            "logo",
            "<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"10\"/></svg>",
        ),
    ];
    assert!(BRAND.windows(2).all(|w| w[0].0 < w[1].0));

    let brand = IconSet::from_static("brand", "brand", BRAND)
        .class("inline-block")
        .notice(Notice {
            title: "Application brand marks",
            spdx: "Proprietary",
            text: "Internal brand SVGs owned by the application.",
        });

    let icons = Icons::builder().set(brand).build()?;
    assert!(
        icons
            .icon("brand-logo")?
            .to_html()
            .contains("class=\"inline-block\"")
    );
    assert!(
        icons
            .icon("brand-flags.be")?
            .to_html()
            .contains("viewBox=\"0 0 3 2\"")
    );
    let notices: Vec<_> = icons.notices().collect();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].title, "Application brand marks");
    Ok(())
}

#[test]
fn cookbook_dynamic_icon_names_with_safe_fallbacks() -> oxblade_icons::Result<()> {
    static CATALOG: &[(&str, &str)] = &[
        (
            "book",
            "<svg viewBox=\"0 0 24 24\"><path d=\"M4 4h16v16H4z\"/></svg>",
        ),
        (
            "fallback",
            "<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>",
        ),
    ];

    let icons = Icons::builder()
        .set(IconSet::from_static("cat", "cat", CATALOG).fallback("fallback"))
        .fallback("cat-fallback")
        .build()?;

    let render_category = |stored_name: &str| -> oxblade_icons::Result<String> {
        match icons.svg(stored_name, "size-5", Attributes::new().decorative()) {
            Ok(svg) => Ok(svg.to_html()),
            Err(Error::InvalidName(_)) => Ok(icons
                .svg("cat-fallback", "size-5", Attributes::new().decorative())?
                .to_html()),
            Err(other) => Err(other),
        }
    };

    assert!(render_category("cat-book")?.contains("<path"));
    assert!(render_category("cat-removed")?.contains("<circle"));
    assert!(render_category("../secret")?.contains("<circle"));
    Ok(())
}

#[test]
fn cookbook_reusable_attribute_presets_and_without() -> oxblade_icons::Result<()> {
    static STROKE: &[(&str, &str)] = &[("arrow", "<svg viewBox=\"0 0 24 24\"><path d=\"M5 12h14\"/></svg>")];

    let icons = Icons::builder()
        .attributes(
            Attributes::new()
                .set("stroke-width", "1.5")
                .set("focusable", "false"),
        )
        .set(IconSet::from_static("stroke", "stroke", STROKE))
        .build()?;

    let toolbar_attrs = || {
        Attributes::new()
            .size(20)
            .set("stroke-width", "2")
            .set("data-slot", "toolbar")
    };

    let compact = toolbar_attrs().without("data-slot").size(16).decorative();

    let html = icons.svg("stroke-arrow", "text-gray-700", compact)?.to_html();
    assert!(html.contains("stroke-width=\"2\""));
    assert!(html.contains("width=\"16\" height=\"16\""));
    assert!(html.contains("focusable=\"false\""));
    assert!(!html.contains("data-slot"));
    Ok(())
}

#[cfg(feature = "laravel")]
#[tokio::test]
async fn cookbook_laravel_config_and_ci_checks() -> Result<(), Box<dyn std::error::Error>> {
    use laravel::{Application, testing::MakesConsoleRequests};
    use oxblade_icons::laravel::{IconsConfig, IconsServiceProvider, SetConfig};
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};

    static UI: &[(&str, &str)] = &[
        (
            "help",
            "<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>",
        ),
        (
            "home",
            "<svg viewBox=\"0 0 24 24\"><path d=\"M3 12l9-9 9 9\"/></svg>",
        ),
    ];

    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_config(|config, _| {
            config.set(IconsConfig {
                class: "icon".into(),
                attributes: Attributes::new().set("focusable", "false"),
                fallback: Some("ui-help".into()),
                sets: [(
                    "ui".into(),
                    SetConfig {
                        class: Some("size-5".into()),
                        ..SetConfig::default()
                    },
                )]
                .into(),
                ..IconsConfig::default()
            });
        })
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(IconsServiceProvider::new().set(IconSet::from_static("ui", "ui", UI)));
        })
        .create();

    app.boot().await.map_err(|e| e.to_string())?;
    let icons = app.resolve::<Icons>().await;
    for required in ["ui-home", "ui-help"] {
        assert!(icons.has(required), "missing icon: {required}");
    }
    let rendered = icons.icon("ui-home")?.to_html();
    assert!(rendered.contains("class=\"icon size-5\""));
    assert!(rendered.contains("focusable=\"false\""));
    app.command("icons:check ui-home ui-help")
        .await
        .assert_successful();
    Ok(())
}
