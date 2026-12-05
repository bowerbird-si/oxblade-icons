//! Compare complete renders of real set files by digest without storing upstream SVG in the oracle.

use oxblade_icons::{Attributes, IconSet, Icons};
use sha2::{Digest, Sha256};
use std::{borrow::Cow, fmt::Write as _, path::PathBuf};

#[test]
#[ignore = "set OXBLADE_SETS_DIR to the generated oxblade-icon-sets checkout"]
fn generated_sets_match_php_digests() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var("OXBLADE_SETS_DIR")?);
    let mut builder = Icons::builder();
    for (name, prefix) in [("heroicons", "heroicon"), ("lucide", "lucide")] {
        let path = root.join(format!("crates/oxblade-{name}/svg"));
        if !path.is_dir() {
            return Err(format!("missing set data: {}", path.display()).into());
        }
        builder = builder.set(IconSet::from_lookup(name, prefix, move |key| {
            std::fs::read_to_string(path.join(format!("{key}.svg")))
                .ok()
                .map(Cow::Owned)
        }));
    }
    let icons = builder.build()?;
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../../conformance/cases/sets.json"))?;
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../conformance/fixtures/sets.json"))?;
    let input = cases["cases"].as_array().ok_or("missing set cases")?;
    let expected = fixture["cases"].as_array().ok_or("missing digest outputs")?;
    assert_eq!(input.len(), expected.len());
    for (case, expected) in input.iter().zip(expected) {
        assert_eq!(case["id"], expected["id"]);
        let mut attributes = Attributes::new();
        for entry in case["attrs"].as_array().ok_or("missing attributes")? {
            attributes = if let Some(flag) = entry.as_str() {
                attributes.flag(flag)
            } else {
                let key = entry[0].as_str().ok_or("missing attribute name")?;
                let value = entry[1]
                    .as_str()
                    .map_or_else(|| entry[1].to_string(), str::to_owned);
                attributes.set(key, value)
            };
        }
        let name = case["name"].as_str().ok_or("missing icon name")?;
        let html = icons
            .svg(name, case["class"].as_str().unwrap_or(""), attributes)?
            .to_html();
        assert_eq!(expected["out"]["bytes"], html.len(), "length for {name}");
        let mut digest = String::new();
        for byte in Sha256::digest(html) {
            write!(digest, "{byte:02x}")?;
        }
        assert_eq!(expected["out"]["sha256"], digest, "digest for {name}");
    }
    Ok(())
}
