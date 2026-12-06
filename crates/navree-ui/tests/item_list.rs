//! ItemList (`ItemList`): rows of items in a side card, split by hairlines, the title and its
//! line cut with an ellipsis.

use navree_ui::assets;
use navree_ui::{Avatar, Badge, Item, ItemList, Size, Uses, View, render};

#[test]
fn each_item_is_a_row_of_the_list() {
    let people = ItemList::new()
        .item(
            Item::new("Imran Qureshi")
                .media(Avatar::initials("Imran Qureshi").size(Size::Md))
                .description("Lead manager"),
        )
        .items([Item::new("Conestoga College")
            .description("Project Management · Jan 2027")
            .aside(Badge::new("Offer received"))]);
    let view = View::new("Lead").body(people.clone());
    let html = render(&people.into());
    assert!(view.uses().has(Uses::SIDE_PARTS));
    assert!(
        html.starts_with(
            r#"<ul data-slot="item-list"><li data-slot="item-list-row"><div data-slot="item">"#
        ),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"<li data-slot="item-list-row">"#).count(),
        2,
        "{html}"
    );
    assert!(html.contains("Offer received"), "{html}");
    assert_eq!(
        render(&ItemList::default().into()),
        r#"<ul data-slot="item-list"></ul>"#
    );
}

#[test]
fn the_sheet_splits_rows_with_hairlines_and_cuts_long_words() {
    let css = String::from_utf8(assets::get("side-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "var(--item-min-h,2.25rem)",
        "text-overflow:ellipsis",
        "[data-slot=item-list-row]",
    ] {
        assert!(css.contains(read), "{read}");
    }
}

#[test]
fn a_list_can_give_its_rows_their_own_least_height_with_the_padding_outside_it() {
    let row = || Item::new("Asha Verma").description("Lead manager");
    for (units, name) in [(9, "9"), (11, "11"), (3, "6"), (13, "14"), (40, "16")] {
        let html = render(&ItemList::new().row_min_height(units).item(row()).into());
        assert!(
            html.starts_with(&format!(
                r#"<ul data-slot="item-list" data-row-h="{name}"><li data-slot="item-list-row">"#
            )),
            "{units}: {html}"
        );
    }
    // 0 keeps the theme's height: the list is drawn as it was.
    assert_eq!(
        render(&ItemList::new().row_min_height(0).item(row()).into()),
        render(&ItemList::new().item(row()).into())
    );
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/side-parts.css");
    let css = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    assert!(
        css.contains(
            "[data-slot=item-list][data-row-h] > [data-slot=item-list-row]{box-sizing:content-box}"
        ),
        "the rows count their content, not their padding and line"
    );
    for (name, rem) in [
        ("6", "1.5rem"),
        ("9", "2.25rem"),
        ("10", "2.5rem"),
        ("11", "2.75rem"),
        ("14", "3.5rem"),
        ("16", "4rem"),
    ] {
        let rule = format!(r#"[data-slot=item-list][data-row-h="{name}"] > *{{min-height:{rem}}}"#);
        assert!(css.contains(&rule), "{rule}");
    }
}
