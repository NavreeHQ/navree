//! A copy field on the inverse surface: its row is marked, the label and the line under it are
//! not, and a field that does not ask is drawn as it was.

use navree_ui::{CopyField, Uses, View, render};

fn field() -> CopyField {
    CopyField::new("key", "Your key", "nk_live_4f9a").help("Shown once.")
}

#[test]
fn a_field_that_does_not_ask_is_drawn_as_before() {
    let out = render(&field().into());
    assert!(
        out.starts_with(r#"<div data-slot="copy-field"><label data-slot="label" for="key">Your key</label><div data-slot="copy-field-row"><input data-slot="input" id="key""#),
        "{out}"
    );
    assert!(!out.contains("data-inverse"), "{out}");
}

#[test]
fn the_inverse_field_marks_its_row_and_nothing_else() {
    let plain = render(&field().into());
    let inverse = render(&field().inverse().into());
    assert_eq!(inverse.matches("data-inverse").count(), 1, "{inverse}");
    assert!(
        inverse.contains(r#"<div data-slot="copy-field-row" data-inverse>"#),
        "{inverse}"
    );
    assert_eq!(inverse.replacen(" data-inverse", "", 1), plain);
    // The label and the help line are outside the row, so they keep the page's colours.
    let row = inverse.find("copy-field-row").unwrap();
    assert!(inverse.find("<label").unwrap() < row);
    assert!(inverse.find("field-description").unwrap() > row);
    // The sheet the field already links draws it.
    assert!(
        View::new("x")
            .body(field().inverse())
            .uses()
            .has(Uses::APP_BLOCKS)
    );
}
