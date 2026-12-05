//! ItemList: a short list of rows in a side card, such as the people on a record or its
//! applications, split by hairlines. No script.

use super::{Item, root_methods};
use crate::node::{Element, Node, Uses, el, into_node};

/// A short list of [`Item`] rows in a side card: the people on a record, its applications.
/// Each row has its media (an [`Avatar`](crate::Avatar), a logo), its title over a quieter line
/// ([`description`](Item::description)), and its [aside](Item::aside) at the end, centred on
/// both lines (a [`Badge`](crate::Badge)). Rows are split by hairlines, are at least 36 px high
/// (the theme's `item_min_height`), and cut a title or a line too long for them with an ellipsis,
/// the whole of it still in the page.
///
/// ```
/// use navree_ui::{Avatar, Item, ItemList, Size, render};
///
/// let people = ItemList::new().item(
///     Item::new("Imran Qureshi")
///         .media(Avatar::initials("Imran Qureshi").size(Size::Md))
///         .description("Lead manager"),
/// );
/// let html = render(&people.into());
/// assert!(html.starts_with(r#"<ul data-slot="item-list"><li data-slot="item-list-row"><div data-slot="item">"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct ItemList {
    el: Element,
    items: Vec<Item>,
}

impl ItemList {
    /// An empty list.
    pub fn new() -> Self {
        Self {
            el: el("ul").slot("item-list").uses(Uses::SIDE_PARTS),
            items: Vec::new(),
        }
    }

    /// Adds a row.
    pub fn item(mut self, item: Item) -> Self {
        self.items.push(item);
        self
    }

    /// Adds rows.
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items.extend(items);
        self
    }

    fn into_node(self) -> Node {
        let rows: Vec<Element> = self
            .items
            .into_iter()
            .map(|item| el("li").slot("item-list-row").child(item))
            .collect();
        self.el.child(rows).into()
    }
}

impl Default for ItemList {
    fn default() -> Self {
        Self::new()
    }
}

root_methods!(ItemList);
into_node!(ItemList);
