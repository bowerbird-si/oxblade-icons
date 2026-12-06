//! Render an inline icon in an oxblade template.

use std::sync::Arc;

use oxblade::{engine::Environment, loader::MemoryLoader};
use oxblade_icons::{IconSet, Icons, blade};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let icons = Icons::builder()
        .set(IconSet::from_static("demo", "demo", &[("dot", "<svg/>")]))
        .build()?;
    let env = blade::register(Environment::builder(MemoryLoader::new()), Arc::new(icons))?.build();
    let html = env.render_str("<x-demo-dot />", Default::default())?;
    assert_eq!(html, "<svg/>");
    println!("{html}");
    Ok(())
}
