//! Render one inline icon without a template engine.
use oxblade_icons::{Attributes, IconSet, Icons};

fn main() -> oxblade_icons::Result<()> {
    static ICONS: &[(&str, &str)] = &[("dot", "<svg><circle cx=\"8\" cy=\"8\" r=\"2\"/></svg>")];
    let icons = Icons::builder()
        .set(IconSet::from_static("demo", "demo", ICONS))
        .build()?;
    println!(
        "{}",
        icons.svg_with("demo-dot", Attributes::new().size(16).decorative())?
    );
    Ok(())
}
