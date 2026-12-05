//! Stacked key-value detail grids (`KeyValues::stacked`) and inline link buttons
//! (`Button::inline`).

use navree_ui::{Button, ButtonVariant, KeyValue, KeyValues, Node, Uses, View, measure, render};

#[test]
fn stacked_writes_clamped_column_counts_from_one_to_four() {
    for (asked, expected) in [(0, "1"), (1, "1"), (2, "2"), (3, "3"), (4, "4"), (8, "4")] {
        let html = render(
            &KeyValues::new()
                .stacked(asked)
                .row(KeyValue::new("Owner", "Ananya Sharma"))
                .row(KeyValue::new(
                    "Company",
                    Button::new("Acme Logistics")
                        .variant(ButtonVariant::Link)
                        .href("/orgs/acme")
                        .inline(),
                ))
                .into(),
        );
        assert!(
            html.starts_with(&format!(
                r#"<dl data-slot="key-values" data-stacked="{expected}">"#
            )),
            "asked {asked}: {html}"
        );
        assert!(
            html.contains(r#"<a data-slot="button" data-variant="link" data-inline href="/orgs/acme">Acme Logistics</a>"#),
            "{html}"
        );
    }
}

#[test]
fn key_values_without_stacked_renders_as_before() {
    let html = render(
        &KeyValues::new()
            .row(KeyValue::new("Region", "Mumbai"))
            .row(KeyValue::new("Seats", "4").mono())
            .into(),
    );
    assert_eq!(
        html,
        concat!(
            r#"<dl data-slot="key-values">"#,
            r#"<div data-slot="key-value"><dt data-slot="key">Region</dt><dd data-slot="value">Mumbai</dd></div>"#,
            r#"<div data-slot="key-value"><dt data-slot="key">Seats</dt><dd data-slot="value" data-mono>4</dd></div>"#,
            "</dl>"
        )
    );
    assert!(!html.contains("data-stacked"));
}

#[test]
fn inline_link_button_sets_data_inline_and_links_looks_without_changing_other_buttons() {
    let inline: Node = Button::new("View contract")
        .variant(ButtonVariant::Link)
        .href("/contracts/9")
        .inline()
        .into();
    assert_eq!(
        render(&inline),
        r#"<a data-slot="button" data-variant="link" data-inline href="/contracts/9">View contract</a>"#
    );
    assert!(measure(&inline).uses.has(Uses::LOOKS));
    assert!(!measure(&inline).uses.has(Uses::CORE));

    let plain_link: Node = Button::new("View contract")
        .variant(ButtonVariant::Link)
        .href("/contracts/9")
        .into();
    assert!(!render(&plain_link).contains("data-inline"));
    assert!(!measure(&plain_link).uses.has(Uses::LOOKS));

    let page = View::new("Details").body(
        KeyValues::new()
            .stacked(2)
            .row(KeyValue::new("Owner", "Ananya")),
    );
    assert!(page.uses().has(Uses::KEY_VALUES));
    assert!(!page.uses().has(Uses::CORE));
}

#[test]
fn stylesheets_read_stacked_and_inline_link_custom_properties() {
    let kv_css = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/key-values.css"),
    )
    .unwrap();
    for needle in [
        "[data-slot=key-values][data-stacked]",
        "var(--kv-stack-gap,.75rem)",
        "var(--kv-stack-inner,.125rem)",
        "--text-detail-key-size,var(--text-caption-size,12px)",
        "--text-detail-value-size,14px",
        "--text-detail-value-weight,500",
        "--text-detail-value-line,20px",
        "color:var(--fg)",
        "text-align:start",
        "overflow-wrap:anywhere",
        r#"[data-slot=key-values][data-stacked="2"]"#,
        r#"[data-slot=key-values][data-stacked="3"]"#,
        r#"[data-slot=key-values][data-stacked="4"]"#,
    ] {
        assert!(
            kv_css.contains(needle),
            "missing `{needle}` in key-values.css"
        );
    }

    let looks_css = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/39-looks.css"),
    )
    .unwrap();
    for needle in [
        "[data-slot=button][data-variant=link][data-inline]",
        "height:auto;padding:0",
        "align-self:flex-start",
        "text-align:start",
        "--text-inline-link-size",
        "--text-inline-link-weight",
        "--text-inline-link-line",
        "--text-inline-link-tracking",
        "--text-inline-link-face",
    ] {
        assert!(
            looks_css.contains(needle),
            "missing `{needle}` in 39-looks.css"
        );
    }
}
