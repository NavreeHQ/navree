//! Masked text (`Text::masked`): an inline value its reader may not see, spaced as one masked
//! value, from the looks sheet.

use navree_ui::assets;
use navree_ui::{Text, Uses, View, render};

#[test]
fn masked_text_is_an_inline_span_that_links_the_looks_sheet() {
    let masked = Text::masked("•••••• 41");
    assert_eq!(
        render(&masked.clone().into()),
        r#"<span data-slot="text" data-masked>•••••• 41</span>"#
    );
    let view = View::new("Lead").body(masked);
    assert!(view.uses().has(Uses::LOOKS));
    assert!(!view.uses().has(Uses::CORE));
}

#[test]
fn the_looks_sheet_spaces_masked_text_and_sets_its_figures_one_width() {
    let looks = std::str::from_utf8(assets::get("looks").expect("the looks sheet").bytes)
        .expect("a stylesheet is text");
    assert!(
        looks.contains(
            "[data-slot=text][data-masked]{letter-spacing:.04em;font-variant-numeric:tabular-nums}"
        ),
        "the masked rule"
    );
}

#[test]
fn masked_text_escapes_what_it_is_given() {
    let html = render(&Text::masked("<b>41</b>").into());
    assert!(html.contains("&lt;b&gt;41&lt;/b&gt;"), "{html}");
}
