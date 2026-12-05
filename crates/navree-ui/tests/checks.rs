//! Checks (`Checks`, `CheckRow`): what is missing from a record, a row each, with the way to
//! add it or a lock and who may.

use navree_ui::assets;
use navree_ui::{CheckRow, Checks, Uses, View, icons, render};

#[test]
fn each_row_says_what_is_missing_and_ends_with_a_link_or_a_lock() {
    let missing = Checks::new("Missing")
        .row(CheckRow::new("Passport expiry date").action("Add", "/leads/241/edit#passport"))
        .row(
            CheckRow::new("Twelfth mark sheet")
                .icon(icons::UPLOAD)
                .action("Upload", "/leads/241/documents"),
        )
        .row(CheckRow::new("Statement of purpose").locked("Lead manager"))
        .row(CheckRow::new("Visa file"));
    let view = View::new("Lead").body(missing.clone());
    let html = render(&missing.into());
    assert!(view.uses().has(Uses::SIDE_PARTS));
    assert!(
        html.starts_with(
            r#"<ul data-slot="checks" aria-label="Missing"><li data-slot="check-row">"#
        ),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"<li data-slot="check-row">"#).count(),
        4,
        "{html}"
    );
    assert!(html.contains(r#"<span data-slot="check-label">Passport expiry date</span><a data-slot="check-action" href="/leads/241/edit#passport">Add</a>"#), "{html}");
    let locked = html
        .find(r#"<span data-slot="check-locked">"#)
        .expect("the lock");
    assert!(html[locked..].contains("Lead manager</span>"), "{html}");
    // The last row has nothing at its end.
    assert!(
        html.ends_with(r#"<span data-slot="check-label">Visa file</span></li></ul>"#),
        "{html}"
    );
}

#[test]
fn the_sheet_reads_the_rows_height_from_the_theme() {
    let css = String::from_utf8(assets::get("side-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "var(--check-h,1.875rem)",
        "[data-slot=check-action]",
        "[data-slot=check-locked]",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
