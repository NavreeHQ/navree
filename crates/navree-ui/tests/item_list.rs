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
