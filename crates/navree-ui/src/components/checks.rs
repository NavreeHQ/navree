//! Checks: what is missing from a record, one row each, with the way to add it or the reason it
//! is locked. No script.

use std::borrow::Cow;

use super::{icon, root_methods};
use crate::html::Href;
use crate::icons::{self, Icon};
use crate::node::{Element, Node, Uses, el, into_node};

/// What is missing from a record, one row each, under a ring of how complete it is: an icon,
/// what is missing ("Passport expiry date"), and at the end either the way to add it ("Add", a
/// bold link) or, for a reader who may not, a lock and who may ("Lead manager"). Rows are split
/// by hairlines. It is a list named by its label.
///
/// ```
/// use navree_ui::{CheckRow, Checks, render};
///
/// let missing = Checks::new("Missing")
///     .row(CheckRow::new("Passport expiry date").action("Add", "/leads/241/edit#passport"))
///     .row(CheckRow::new("Statement of purpose").locked("Lead manager"));
/// let html = render(&missing.into());
/// assert!(html.starts_with(r#"<ul data-slot="checks" aria-label="Missing">"#));
/// assert!(html.contains(r#"<a data-slot="check-action" href="/leads/241/edit#passport">Add</a>"#));
/// assert!(html.contains(r#"<span data-slot="check-locked">"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Checks {
    el: Element,
    rows: Vec<CheckRow>,
}

impl Checks {
    /// An empty list named `label` for assistive technology.
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            el: el("ul")
                .slot("checks")
                .attr("aria-label", label.into())
                .uses(Uses::SIDE_PARTS),
            rows: Vec::new(),
        }
    }

    /// Adds a row.
    pub fn row(mut self, row: CheckRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds rows.
    pub fn rows(mut self, rows: impl IntoIterator<Item = CheckRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    fn into_node(self) -> Node {
        self.el.children(self.rows).into()
    }
}

/// One row of [`Checks`]: what is missing, and what the reader can do about it.
#[derive(Clone, Debug)]
#[must_use]
pub struct CheckRow {
    label: Node,
    glyph: Icon,
    end: End,
}

/// What stands at the end of a row.
#[derive(Clone, Debug)]
enum End {
    None,
    Action(Node, Href),
    Locked(Node),
}

impl CheckRow {
    /// A row saying what is missing: `label`.
    pub fn new(label: impl Into<Node>) -> Self {
        Self {
            label: label.into(),
            glyph: icons::CIRCLE_PLUS,
            end: End::None,
        }
    }

    /// Draws `glyph` before the words in place of a plus in a circle.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.glyph = glyph;
        self
    }

    /// Ends the row with a bold link reading `label` to `href`: the way to add it.
    pub fn action(mut self, label: impl Into<Node>, href: impl Into<Href>) -> Self {
        self.end = End::Action(label.into(), href.into());
        self
    }

    /// Ends the row with a lock and `text`, quieter: the reader may not add it, and `text` says
    /// who may.
    pub fn locked(mut self, text: impl Into<Node>) -> Self {
        self.end = End::Locked(text.into());
        self
    }

    fn into_node(self) -> Node {
        let end: Node = match self.end {
            End::None => Node::Empty,
            End::Action(label, href) => el("a").slot("check-action").href(href).child(label).into(),
            End::Locked(text) => el("span")
                .slot("check-locked")
                .children((icon(icons::LOCK), text))
                .into(),
        };
        el("li")
            .slot("check-row")
            .children((
                icon(self.glyph),
                el("span").slot("check-label").child(self.label),
                end,
            ))
            .into()
    }
}

root_methods!(Checks);
into_node!(Checks, CheckRow);
