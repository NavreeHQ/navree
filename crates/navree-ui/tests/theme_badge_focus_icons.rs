//! A theme's sizes hold a badge's padding, a compact badge's height and padding, the gap between
//! a control and its focus ring and the width of an icon's stroke; the sheets read them with
//! today's value behind each, and a theme that sets none writes what it wrote.

use navree_ui::theme::{Shape, Sizes, Theme, ThemeId};
use navree_ui::{Badge, Uses, View, render};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn shaped() -> Theme {
    agra()
        .with_shape(
            Shape::new().sizes(
                Sizes::new()
                    .badge_height(22)
                    .badge_padding_x(8)
                    .badge_compact_height(22)
                    .badge_compact_padding_x(8)
                    .focus_offset(1)
                    .icon_stroke(1.8),
            ),
        )
        .unwrap()
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn a_theme_writes_each_size_as_a_custom_property() {
    let css = shaped().css().unwrap();
    for property in [
        "--badge-h:22px",
        "--badge-px:8px",
        "--badge-compact-h:22px",
        "--badge-compact-px:8px",
        "--focus-offset:1px",
        "--icon-stroke:1.8",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
}

#[test]
fn a_ring_set_apart_leaves_a_fields_border_as_it_is() {
    let css = shaped().css().unwrap();
    assert!(css.contains("--focus-border:var(--line-2)"), "{css}");
    // A theme that does not set the offset leaves the ring over the border.
    let other = agra()
        .with_shape(Shape::new().sizes(Sizes::new().icon_stroke(1.5)))
        .unwrap();
    assert!(!other.css().unwrap().contains("focus"));
}

#[test]
fn a_theme_that_sets_none_writes_none() {
    for name in ["badge-px", "badge-compact", "focus-", "icon-stroke"] {
        assert!(!agra().css().unwrap().contains(name), "{name}");
    }
    let only_height = agra()
        .with_shape(Shape::new().sizes(Sizes::new().badge_height(22)))
        .unwrap()
        .css()
        .unwrap();
    for name in ["badge-px", "badge-compact", "focus-", "icon-stroke"] {
        assert!(!only_height.contains(name), "{name}");
    }
}

#[test]
fn a_part_drawn_in_another_theme_loses_the_focus_gap_and_its_border() {
    let css = shaped().css().unwrap();
    let reset = css
        .lines()
        .find(|line| line.contains(":initial"))
        .expect("the reset block");
    for name in ["focus-offset", "focus-border", "icon-stroke", "badge-px"] {
        assert!(
            reset.contains(&format!("--{name}:initial")),
            "{name}: {reset}"
        );
    }
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_them() {
    let theme = shaped();
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let json = theme.to_json();
    assert!(
        json.contains("icon-stroke") && json.contains("\"1.8\""),
        "{json}"
    );
    let rust = theme.to_rust("navree::ui");
    for call in [
        ".badge_padding_x(8)",
        ".badge_compact_height(22)",
        ".badge_compact_padding_x(8)",
        ".focus_offset(1)",
        ".icon_stroke(1.8)",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
}

#[test]
fn values_out_of_range_are_refused_by_name() {
    let refused = agra().with_shape(
        Shape::new().sizes(
            Sizes::new()
                .badge_padding_x(17)
                .badge_compact_height(13)
                .focus_offset(9)
                .icon_stroke(3.5),
        ),
    );
    let text = format!("{:?}", refused.unwrap_err());
    for name in ["badge-px", "badge-compact-h", "focus-offset", "icon-stroke"] {
        assert!(text.contains(name), "{name}: {text}");
    }
    let nan = agra().with_shape(Shape::new().sizes(Sizes::new().icon_stroke(f64::NAN)));
    assert!(nan.is_err());
}

#[test]
fn the_sheets_read_the_values_with_the_toolkits_own_behind_them() {
    let base = source("styles/00-base.css");
    assert!(base.contains(
        ":focus-visible{outline:var(--btn-focus-outline,2px solid var(--ring));outline-offset:var(--focus-offset,2px);box-shadow:var(--btn-focus-shadow)}"
    ));
    assert!(base.contains("stroke-width:var(--icon-stroke,1.75)"));
    let controls = source("styles/10-controls.css");
    assert_eq!(
        controls
            .matches("outline-offset:var(--focus-offset,-1px);border-color:var(--field-focus-line,var(--field-focus-border,var(--focus-border,transparent)));box-shadow:var(--field-focus-shadow)")
            .count(),
        2
    );
    let display = source("styles/20-display.css");
    assert!(display.contains("padding:0 var(--badge-px,.375rem)"));
    let looks = source("styles/39-looks.css");
    assert!(looks.contains("[data-slot=badge][data-size=compact]{height:var(--badge-compact-h,1.125rem);padding:0 var(--badge-compact-px,.3125rem);font-size:11px}"));
}

#[test]
fn a_compact_badge_is_a_flag_and_links_the_looks_sheet() {
    let plain = Badge::new("Internal");
    let compact = Badge::new("Internal").compact();
    assert_eq!(
        render(&plain.clone().into()),
        r#"<span data-slot="badge">Internal</span>"#
    );
    assert_eq!(
        render(&compact.clone().into()),
        r#"<span data-slot="badge" data-size="compact">Internal</span>"#
    );
    let linked = |badge: Badge| View::new("x").body(badge).to_html();
    assert!(!linked(plain).contains("looks-"));
    assert!(linked(compact).contains("looks-"));
    let _ = Uses::LOOKS;
}
