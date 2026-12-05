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
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons)).build();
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
fn missing_prefix_component_does_not_use_fallback() -> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder()
        .set(IconSet::from_static("demo", "demo", &[("dot", "<svg/>")]).fallback("dot"))
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons)).build();
    assert!(env.render_str("<x-demo-missing />", Default::default()).is_err());
    assert_eq!(
        env.render_str("@svg('demo-missing')", Default::default())?,
        "<svg/>"
    );
    Ok(())
}
