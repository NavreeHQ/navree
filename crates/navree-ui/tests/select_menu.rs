//! SelectMenu (`SelectMenu`): a label, then a box drawn as a select's that opens a menu, and the
//! same box locked for a reader who may not change it.

use navree_ui::assets;
use navree_ui::{MenuItem, SelectMenu, Uses, View, render};

fn status() -> SelectMenu {
    SelectMenu::new("Lead status", "Assigned")
        .item(MenuItem::post("Assigned", "/leads/241/status/assigned"))
        .item(MenuItem::post("Cold", "/leads/241/status/cold"))
}

#[test]
fn the_box_opens_a_menu_of_posts_and_is_named_by_the_label_and_its_value() {
    let view = View::new("Lead").body(status());
    let html = view.to_html();
    assert!(view.uses().has(Uses::RECORD_PARTS));
    assert!(
        html.contains(r#"<div data-slot="select-menu"><span data-slot="select-menu-label" id="select-menu-lead-status-label">Lead status</span>"#),
        "{html}"
    );
    assert!(html.contains(r#"data-select-menu-box"#), "{html}");
    assert!(
        html.contains(
            r#"aria-labelledby="select-menu-lead-status-label select-menu-lead-status-trigger""#
        ),
        "{html}"
    );
    assert!(
        html.contains(r#"id="select-menu-lead-status-trigger""#),
        "{html}"
    );
    assert!(
        html.contains(r#"popovertarget="select-menu-lead-status""#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="select-menu-value">Assigned</span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"formaction="/leads/241/status/cold""#),
        "{html}"
    );
}

#[test]
fn a_locked_box_opens_nothing_and_shows_a_lock() {
    let html = render(&status().disabled(true).into());
    assert!(
        html.contains(r#"<button data-slot="select-menu-box" id="select-menu-lead-status-trigger" type="button" disabled aria-labelledby="select-menu-lead-status-label select-menu-lead-status-trigger">"#),
        "{html}"
    );
    assert!(!html.contains("popovertarget"), "{html}");
    assert!(!html.contains("/leads/241/status/cold"), "{html}");
}

#[test]
fn two_menus_with_one_label_can_be_told_apart_by_their_ids() {
    let html = render(&status().menu_id("status-top").into());
    assert!(html.contains(r#"id="status-top-label""#), "{html}");
    assert!(html.contains(r#"popovertarget="status-top""#), "{html}");
}

#[test]
fn the_sheet_draws_the_box_as_a_field_of_the_theme() {
    let css = String::from_utf8(assets::get("record-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "var(--select-menu-w,9rem)",
        "var(--field-sm,var(--control-sm,1.75rem))",
        "var(--radius-field,var(--radius))",
        "var(--field-disabled,var(--ink-2))",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
