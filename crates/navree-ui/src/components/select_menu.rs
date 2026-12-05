//! SelectMenu: a label, then a box drawn as a select's that opens a menu of actions, such as a
//! record's status and the statuses it can move to.

use super::{Button, DropdownMenu, MenuItem, Size, icon, root_methods};
use crate::icons;
use crate::marketing::slug;
use crate::node::{Element, Node, Uses, el, into_node};

/// A label, then a box drawn as a select's, showing the current value and opening a menu of
/// what it can change to: "Lead status [Assigned ▾]". Each item is a [`MenuItem`], most often a
/// [`MenuItem::post`] that moves the record and comes back to the page. It needs no form: the
/// menu is the toolkit's [`DropdownMenu`], a popover the browser opens with no script, and a
/// posting item needs the core runtime, as a menu's does.
///
/// [Disabled](Self::disabled), the box is drawn disabled with a lock before the value and opens
/// nothing: a reader who may not change it sees where it stands.
///
/// ```
/// use navree_ui::{MenuItem, SelectMenu, render};
///
/// let status = SelectMenu::new("Lead status", "Assigned")
///     .item(MenuItem::post("Contacted", "/leads/241/status/contacted"))
///     .item(MenuItem::post("Cold", "/leads/241/status/cold"));
/// let html = render(&status.into());
/// assert!(html.contains(r#"<span data-slot="select-menu-label" id="select-menu-lead-status-label">Lead status</span>"#));
/// assert!(html.contains(r#"popovertarget="select-menu-lead-status""#));
/// assert!(html.contains(r#"<span data-slot="select-menu-value">Assigned</span>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct SelectMenu {
    el: Element,
    label: String,
    current: Node,
    items: Vec<MenuItem>,
    disabled: bool,
    menu_id: Option<String>,
}

impl SelectMenu {
    /// A select menu labelled `label`, showing `current`.
    pub fn new(label: impl Into<String>, current: impl Into<Node>) -> Self {
        Self {
            el: el("div").slot("select-menu").uses(Uses::RECORD_PARTS),
            label: label.into(),
            current: current.into(),
            items: Vec::new(),
            disabled: false,
            menu_id: None,
        }
    }

    /// Adds an item to the menu.
    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items to the menu.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Draws the box disabled, with a lock before the value, opening nothing. `false` leaves
    /// it as it is.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the menu's id, which its label's and its box's ids start with. Without it the id is
    /// made from the label (`select-menu-lead-status`): give one when a page has two select
    /// menus with the same label.
    pub fn menu_id(mut self, id: impl Into<String>) -> Self {
        self.menu_id = Some(id.into());
        self
    }

    fn into_node(self) -> Node {
        let id = self
            .menu_id
            .unwrap_or_else(|| format!("select-menu-{}", slug(&self.label)));
        let label_id = format!("{id}-label");
        let trigger_id = format!("{id}-trigger");
        let value = el("span").slot("select-menu-value").child(self.current);
        let label = el("span")
            .slot("select-menu-label")
            .attr("id", label_id.clone())
            .child(self.label);
        let named_by = format!("{label_id} {trigger_id}");
        let control: Node = if self.disabled {
            el("button")
                .slot("select-menu-box")
                .attr("id", trigger_id)
                .attr("type", "button")
                .flag("disabled", true)
                .attr("aria-labelledby", named_by)
                .children((icon(icons::LOCK), value, icon(icons::CHEVRON_DOWN)))
                .into()
        } else {
            let trigger = Button::new(value)
                .size(Size::Sm)
                .icon_end(icons::CHEVRON_DOWN)
                .attr("data-select-menu-box", "")
                .attr("aria-labelledby", named_by);
            let mut menu = DropdownMenu::button(id, trigger);
            for item in self.items {
                menu = menu.item(item);
            }
            menu.into()
        };
        self.el.children((label, control)).into()
    }
}

root_methods!(SelectMenu);
into_node!(SelectMenu);
