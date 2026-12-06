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

    /// Gives this list's rows their own least height, in units of 4px (6 to 12, 14 or 16; any
    /// other is the nearest): the height of a row's content, with its padding and its hairline
    /// outside it, as a design's boards draw a list whose rows are 44 px and then padded. One
    /// list of people can be 36 px a row while a list of applications is 44. A row with more in
    /// it grows. 0 keeps the theme's `item_min_height`, which counts the padding in. Without
    /// it: the theme's.
    ///
    /// ```
    /// use navree_ui::{Item, ItemList, render};
    ///
    /// let html = render(&ItemList::new().row_min_height(9).item(Item::new("Asha Verma")).into());
    /// assert!(html.starts_with(r#"<ul data-slot="item-list" data-row-h="9">"#), "{html}");
    /// ```
    pub fn row_min_height(mut self, units: u8) -> Self {
        let name = match units {
            0 => return self,
            1..=6 => "6",
            7 => "7",
            8 => "8",
            9 => "9",
            10 => "10",
            11 => "11",
            12 => "12",
            13 | 14 => "14",
            _ => "16",
        };
        self.el = self.el.attr("data-row-h", name);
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
