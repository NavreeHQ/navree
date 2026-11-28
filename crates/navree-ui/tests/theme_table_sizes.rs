//! A theme's table sizes: the height of a row at the default density and of the heading row, and
//! the padding of a cell. They are written as custom properties, carried by the short form, the
//! stored theme and the Rust export, checked for range, and a theme that sets none writes none.

use navree_ui::theme::{ImportError, Shape, Sizes, TableSizes, Theme, ThemeId};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn sizes() -> Sizes {
    Sizes::new().avatar(30).tables(
        TableSizes::new()
            .row_height(46)
            .head_height(37)
            .padding_x(16)
            .padding_y(12),
    )
}

#[test]
fn a_theme_writes_each_table_size_in_pixels_and_a_theme_that_sets_none_writes_none() {
    let theme = agra().with_shape(Shape::new().sizes(sizes())).unwrap();
    let css = theme.css().unwrap();
    for property in [
        "--table-row-h:46px",
        "--table-head-h:37px",
        "--table-pad-x:16px",
        "--table-pad-y:12px",
        "--avatar:30px",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    let plain = agra().css().unwrap();
    assert!(!plain.contains("--table-"), "{plain}");
    // One size alone writes one property.
    let one = agra()
        .with_shape(Shape::new().sizes(Sizes::new().tables(TableSizes::new().row_height(40))))
        .unwrap();
    let css = one.css().unwrap();
    assert!(css.contains("--table-row-h:40px"), "{css}");
    assert!(
        !css.contains("--table-head-h") && !css.contains("--table-pad"),
        "{css}"
    );
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_them_beside_the_avatar() {
    let theme = agra().with_shape(Shape::new().sizes(sizes())).unwrap();
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.short_form(), theme.short_form());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    assert!(
        rust.contains(
            ".tables(TableSizes::new().row_height(46).head_height(37).padding_x(16).padding_y(12))"
        ),
        "{rust}"
    );
    assert!(rust.contains(".avatar(30)"), "{rust}");
    assert!(rust.contains("TableSizes"), "{rust}");
    // The avatar's own short form reads as it did: its group and key did not move.
    let avatar_only = agra()
        .with_shape(Shape::new().sizes(Sizes::new().avatar(30)))
        .unwrap();
    assert!(
        avatar_only.short_form().contains("-aa"),
        "{}",
        avatar_only.short_form()
    );
    let back = Theme::from_short_form(avatar_only.short_form()).unwrap();
    assert_eq!(back.shape(), avatar_only.shape());
}

#[test]
fn a_table_size_out_of_range_is_refused_by_its_name() {
    for (sizes, name, rule) in [
        (
            Sizes::new().tables(TableSizes::new().row_height(10)),
            "table-row-h",
            "This takes 24 to 96 px.",
        ),
        (
            Sizes::new().tables(TableSizes::new().head_height(120)),
            "table-head-h",
            "This takes 24 to 96 px.",
        ),
        (
            Sizes::new().tables(TableSizes::new().padding_x(60)),
            "table-pad-x",
            "This takes 0 to 48 px.",
        ),
        (
            Sizes::new().tables(TableSizes::new().padding_y(49)),
            "table-pad-y",
            "This takes 0 to 48 px.",
        ),
    ] {
        match agra().with_shape(Shape::new().sizes(sizes)) {
            Err(ImportError::Fields(fields)) => {
                assert_eq!(fields, vec![(name.to_owned(), rule.to_owned())]);
            }
            other => panic!("{name}: {other:?}"),
        }
    }
}
