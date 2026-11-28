//! Checklist: a short list of lines, each led by a mark: a tick, a status badge, or nothing.

use super::{Spacing, icon};
use crate::icons;
use crate::node::{Element, Node, Uses, el, into_node};

/// How a [`Checklist`] looks. Each look sets the text's size, the mark's size and colour, and
/// the distances between rows and between a mark and its line together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChecklistVariant {
    /// The label's text size and a 14 px tick in the text colour: the default.
    #[default]
    Compact,
    /// The body's text size and a 16 px tick in the success colour.
    Body,
    /// A step above the body's size, a 18 px tick in the success colour and each line centred
    /// on its mark: a list of what a page offers, beside a sign-in form.
    Large,
}

/// The mark that leads a line.
#[derive(Clone, Debug)]
enum Lead {
    Tick,
    Status(Node),
    None,
}

/// One line of a [`Checklist`].
#[derive(Clone, Debug)]
#[must_use]
pub struct ChecklistItem {
    lead: Lead,
    text: Node,
}

impl ChecklistItem {
    /// A line led by a tick.
    pub fn new(text: impl Into<Node>) -> Self {
        Self {
            lead: Lead::Tick,
            text: text.into(),
        }
    }

    /// A line led by a status: a [`Badge`](crate::Badge) or any small node, which keeps its
    /// own size and is followed by a fixed gap.
    pub fn status(status: impl Into<Node>, text: impl Into<Node>) -> Self {
        Self {
            lead: Lead::Status(status.into()),
            text: text.into(),
        }
    }

    /// A line with no mark.
    pub fn plain(text: impl Into<Node>) -> Self {
        Self {
            lead: Lead::None,
            text: text.into(),
        }
    }

    fn into_node(self) -> Node {
        let lead = match self.lead {
            Lead::Tick => Some(
                el("span")
                    .slot("checklist-lead")
                    .attr("data-kind", "tick")
                    .child(icon(icons::CHECK)),
            ),
            Lead::Status(status) => Some(
                el("span")
                    .slot("checklist-lead")
                    .attr("data-kind", "status")
                    .child(status),
            ),
            Lead::None => None,
        };
        el("li")
            .slot("checklist-item")
            .child(lead)
            .child(el("span").slot("checklist-text").child(self.text))
            .into()
    }
}

/// A short list of lines, each led by a tick, a status badge or nothing.
///
/// ```
/// use navree_ui::{Checklist, ChecklistItem, ChecklistVariant, render};
///
/// let list = Checklist::new()
///     .variant(ChecklistVariant::Body)
///     .item(ChecklistItem::new("Your account is verified"))
///     .item(ChecklistItem::plain("Invoices go out on the 1st"));
/// let html = render(&list.into());
/// assert!(html.starts_with(r#"<ul data-slot="checklist" data-variant="body">"#));
/// assert_eq!(html.matches("checklist-lead").count(), 1);
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Checklist {
    el: Element,
    items: Vec<ChecklistItem>,
}

impl Checklist {
    /// An empty list. Its styles are in a sheet of their own, linked by a page that draws one.
    pub fn new() -> Self {
        Self {
            el: el("ul").slot("checklist").uses(Uses::CHECKLIST),
            items: Vec::new(),
        }
    }

    /// Adds a line.
    pub fn item(mut self, item: ChecklistItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds lines.
    pub fn items(mut self, items: impl IntoIterator<Item = ChecklistItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the look. [`ChecklistVariant::Compact`], the default, writes nothing.
    pub fn variant(mut self, variant: ChecklistVariant) -> Self {
        self.el = self.el.attr_opt(
            "data-variant",
            match variant {
                ChecklistVariant::Compact => None,
                ChecklistVariant::Body => Some("body"),
                ChecklistVariant::Large => Some("large"),
            },
        );
        self
    }

    /// Sets the gap between lines: 10 px in a compact list, 12 px in a body list and 14 px
    /// in a large one.
    pub fn spacing(mut self, spacing: Spacing) -> Self {
        self.el = self.el.attr("data-rows", spacing.step());
        self
    }

    fn into_node(self) -> Node {
        self.el.child(self.items).into()
    }
}

impl Default for Checklist {
    fn default() -> Self {
        Self::new()
    }
}

super::root_methods!(Checklist);
into_node!(ChecklistItem, Checklist);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render;

    #[test]
    fn a_line_is_led_by_a_tick_a_status_or_nothing() {
        let out = render(
            &Checklist::new()
                .item(ChecklistItem::new("Verified"))
                .item(ChecklistItem::status(
                    crate::Badge::new("Next"),
                    "Add a billing contact",
                ))
                .item(ChecklistItem::plain("Paid on the 1st"))
                .into(),
        );
        assert_eq!(out.matches(r#"data-kind="tick""#).count(), 1, "{out}");
        assert_eq!(out.matches(r#"data-kind="status""#).count(), 1, "{out}");
        assert_eq!(out.matches("checklist-lead").count(), 2, "{out}");
        assert!(
            out.contains(r#"<span data-slot="checklist-text">Paid on the 1st</span></li>"#),
            "{out}"
        );
        assert!(out.starts_with(r#"<ul data-slot="checklist">"#), "{out}");
    }

    #[test]
    fn the_looks_and_the_spacing_are_attributes_and_text_is_escaped() {
        let out = render(
            &Checklist::new()
                .variant(ChecklistVariant::Large)
                .spacing(Spacing::Px14)
                .item(ChecklistItem::new("<i>x</i>"))
                .into(),
        );
        assert!(
            out.starts_with(r#"<ul data-slot="checklist" data-variant="large" data-rows="14">"#),
            "{out}"
        );
        assert!(!out.contains("<i>"), "{out}");
    }
}
