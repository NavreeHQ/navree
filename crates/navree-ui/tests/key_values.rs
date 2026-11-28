//! The key and value list: the markup of each look it takes, held as it is, and what a page
//! that draws one loads.

use navree_ui::assets::{self, get};
use navree_ui::{
    Badge, KeyColor, KeyValue, KeyValues, KeyValuesVariant, Node, Spacing, Uses, View, render,
};

fn html(list: KeyValues) -> String {
    render(&list.into())
}

fn row(key: &'static str, value: &'static str) -> KeyValue {
    KeyValue::new(key, value)
}

/// A list that asks for nothing writes a description list and no option at all.
#[test]
fn the_plain_look_is_held() {
    assert_eq!(
        html(
            KeyValues::new()
                .row(row("Region", "Mumbai"))
                .row(row("Seats", "4").mono())
        ),
        concat!(
            r#"<dl data-slot="key-values">"#,
            r#"<div data-slot="key-value"><dt data-slot="key">Region</dt><dd data-slot="value">Mumbai</dd></div>"#,
            r#"<div data-slot="key-value"><dt data-slot="key">Seats</dt><dd data-slot="value" data-mono>4</dd></div>"#,
            "</dl>"
        )
    );
}

#[test]
fn the_divided_look_is_held() {
    assert_eq!(
        html(
            KeyValues::new()
                .variant(KeyValuesVariant::Divided)
                .spacing(Spacing::Px9)
                .gap(Spacing::Px16)
                .row(row("Account", "Savings"))
        ),
        concat!(
            r#"<dl data-slot="key-values" data-variant="divided" data-rows="9" data-between="16">"#,
            r#"<div data-slot="key-value"><dt data-slot="key">Account</dt><dd data-slot="value">Savings</dd></div>"#,
            "</dl>"
        )
    );
}

#[test]
fn the_summary_look_is_held() {
    assert_eq!(
        html(
            KeyValues::new()
                .variant(KeyValuesVariant::Summary)
                .spacing(Spacing::Px12)
                .gap(Spacing::Px16)
                .total_spacing(Spacing::Px14)
                .key_color(KeyColor::Text)
                .large_total()
                .strong_total_line()
                .row(
                    KeyValue::new("Seats", "₹1,200")
                        .note("8 seats at ₹150")
                        .mono()
                )
                .row(KeyValue::new("Total", "₹1,416").total().mono())
        ),
        concat!(
            r#"<dl data-slot="key-values" data-variant="summary" data-rows="12" data-between="16" "#,
            r#"data-total-space="14" data-keys="text" data-total-size="large" data-total-line="strong">"#,
            r#"<div data-slot="key-value"><dt data-slot="key">Seats<span data-slot="key-note">8 seats at ₹150</span></dt>"#,
            r#"<dd data-slot="value" data-mono>₹1,200</dd></div>"#,
            r#"<div data-slot="key-value" data-total><dt data-slot="key">Total</dt>"#,
            r#"<dd data-slot="value" data-mono>₹1,416</dd></div>"#,
            "</dl>"
        )
    );
}

/// The one look that sets the values beside their keys, and a badge as a value.
#[test]
fn a_value_beside_its_key_and_a_badge_as_a_value_are_held() {
    assert_eq!(
        html(
            KeyValues::new()
                .values_beside()
                .row(KeyValue::new("Status", Badge::new("Active")))
        ),
        concat!(
            r#"<dl data-slot="key-values" data-values="beside">"#,
            r#"<div data-slot="key-value"><dt data-slot="key">Status</dt>"#,
            r#"<dd data-slot="value"><span data-slot="badge">Active</span></dd></div>"#,
            "</dl>"
        )
    );
}

fn linked(html: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let (mut scripts, mut sheets) = (Vec::new(), Vec::new());
    for asset in assets::FILES {
        let url = format!(
            "{}/{}-{}.{}",
            assets::MOUNT,
            asset.name,
            asset.hash,
            asset.ext
        );
        if html.contains(&url) {
            match asset.ext {
                "js" => scripts.push(asset.name),
                "css" => sheets.push(asset.name),
                _ => {}
            }
        }
    }
    (scripts, sheets)
}

/// The list's styles are in a sheet of their own: the sheet every page loads has none of
/// them, and a page links the sheet only when it draws a list.
#[test]
fn only_a_page_that_draws_a_list_links_its_sheet() {
    let sheet = std::str::from_utf8(get("key-values").expect("the sheet is built").bytes)
        .expect("a stylesheet is text");
    assert!(sheet.contains("[data-slot=key-values]"));
    let core = std::str::from_utf8(get("navree-ui").expect("the core sheet").bytes)
        .expect("a stylesheet is text");
    assert!(
        !core.contains("key-values"),
        "no rule of the list is in the core sheet"
    );

    let page = |body: Node| linked(&View::new("x").body(body).to_html());
    let list: Node = KeyValues::new().row(row("a", "b")).into();
    assert_eq!(page(list), (vec![], vec!["navree-ui", "key-values"]));
    assert_eq!(page(Badge::new("a").into()), (vec![], vec!["navree-ui"]));
    assert_eq!(assets::scripts(Uses::KEY_VALUES).count(), 0);
}
