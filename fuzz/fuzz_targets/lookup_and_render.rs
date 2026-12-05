#![no_main]

use libfuzzer_sys::fuzz_target;
use oxblade_icons::{Attributes, IconSet, Icons};

fuzz_target!(|bytes: &[u8]| {
    let Ok(input) = std::str::from_utf8(bytes) else {
        return;
    };
    let Some((name, value)) = input.split_once('\n') else {
        return;
    };
    let Some((key, title)) = value.split_once('\n') else {
        return;
    };
    let built = Icons::builder()
        .set(IconSet::from_static(
            "default",
            "",
            &[("dot", "<svg><circle/></svg>")],
        ))
        .fallback("dot")
        .build();
    let Ok(registry) = built else {
        unreachable!("the static fuzz test set always has its fallback")
    };
    if let Ok(svg) = registry.svg_with(name, Attributes::new().set(key, title).set("title", title)) {
        let rendered = svg.to_html();
        assert_eq!(rendered, svg.to_html());
    }
});
