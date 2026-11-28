//! The title and the description of an item have styles of their own in the theme's type scale, and
//! a theme that sets none draws them as they were drawn.

use navree_ui::theme::{Shape, TextStyle, Theme, ThemeId, TypeScale};
use navree_ui::{Item, render};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn shaped() -> Theme {
    agra()
        .with_shape(
            Shape::new().type_scale(
                TypeScale::new()
                    .item_title(TextStyle::px(15).weight(600))
                    .item_description(TextStyle::px(12).line(1.42)),
            ),
        )
        .unwrap()
}

#[test]
fn a_theme_writes_the_title_and_the_description_styles() {
    let css = shaped().css().unwrap();
    for property in [
        "--text-item-title-size:15px",
        "--text-item-title-weight:600",
        "--text-item-description-size:12px",
        "--text-item-description-line:1.42",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    assert!(!agra().css().unwrap().contains("text-item"));
    let theme = shaped();
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(
        Theme::from_json(&theme.to_json()).unwrap().shape(),
        theme.shape()
    );
    let rust = theme.to_rust("navree::ui");
    assert!(
        rust.contains(".item_title(TextStyle::px(15).weight(600))"),
        "{rust}"
    );
    assert!(
        rust.contains(".item_description(TextStyle::px(12).line(1.42))"),
        "{rust}"
    );
}

#[test]
fn the_sheet_reads_them_with_todays_values_behind_and_an_item_is_drawn_as_it_was() {
    let sheet = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/20-display.css"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    let title = sheet
        .lines()
        .find(|line| line.starts_with("[data-slot=item-title]{"))
        .unwrap();
    assert!(
        title.contains("font-weight:var(--text-item-title-weight,500)"),
        "{title}"
    );
    assert!(
        title.contains("font-size:var(--text-item-title-size);"),
        "no value of its own: {title}"
    );
    let description = sheet
        .lines()
        .find(|line| line.starts_with("[data-slot=item-description]{"))
        .unwrap();
    assert!(
        description.contains("font-size:var(--text-item-description-size,13px)"),
        "{description}"
    );
    let out = render(&Item::new("Mono").description("A choice").into());
    assert!(out.contains(r#"data-slot="item-title">Mono"#), "{out}");
}
