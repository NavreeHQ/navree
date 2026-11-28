//! A page title drawn in the mono face has a style of its own in the theme's type scale, and one
//! that sets none draws the title as it did.

use navree_ui::theme::{Face, Shape, TextStyle, Theme, ThemeId, TypeScale};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn shaped() -> Theme {
    agra()
        .with_shape(
            Shape::new().type_scale(
                TypeScale::new()
                    .page_title(TextStyle::px(28).weight(600).face(Face::Display))
                    .page_title_mono(TextStyle::px(26).weight(500).tracking(-0.01)),
            ),
        )
        .unwrap()
}

#[test]
fn a_theme_writes_the_mono_titles_style_beside_the_titles() {
    let css = shaped().css().unwrap();
    for property in [
        "--text-page-title-size:28px",
        "--text-page-title-mono-size:26px",
        "--text-page-title-mono-weight:500",
        "--text-page-title-mono-tracking:-0.01em",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    assert!(!agra().css().unwrap().contains("page-title-mono"));
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_it() {
    let theme = shaped();
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    assert!(
        rust.contains(".page_title_mono(TextStyle::px(26).weight(500).tracking(-0.01))"),
        "{rust}"
    );
}

#[test]
fn the_rule_of_a_mono_title_reads_the_step_with_the_titles_own_values_behind_it() {
    let sheet = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/41-shell-parts.css"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    let rule = sheet
        .lines()
        .find(|line| line.starts_with("[data-slot=page-title][data-face=mono]{font-size:"))
        .expect("the mono title's rule");
    for (own, behind) in [
        ("size", "var(--text-page-title-size,1.25rem)"),
        ("weight", "var(--text-page-title-weight,600)"),
        ("line", "var(--text-page-title-line,1.25)"),
        ("tracking", "var(--text-page-title-tracking,-.01em)"),
    ] {
        assert!(
            rule.contains(&format!("var(--text-page-title-mono-{own},{behind})")),
            "{own}: {rule}"
        );
    }
}
