//! Pips: a small count drawn as marks lit out of a few, such as a lead's walk-ins as flames.
//! No script.

use super::root_methods;
use crate::html::Href;
use crate::icons::{self, Icon};
use crate::node::{Element, Node, Uses, el, into_node};

/// A small count drawn as marks lit out of a few, then the count in words: "🔥🔥🔥 · · 3
/// walk-ins", where three flames of five are lit. The marks are a link when given an
/// [`href`](Self::href) (to the log the count comes from), and a node can follow the words, such
/// as a button that adds one ("Record walk-in", a [`Button::post`](crate::Button::post) drawn as
/// a [link](crate::ButtonVariant::Link)).
///
/// The words are what a screen reader hears: the marks are a picture of them. When the marks
/// are a link the link carries the words, and the words beside it are not read twice.
///
/// ```
/// use navree_ui::{Pips, render};
///
/// let walk_ins = Pips::new(3, 5, "3 walk-ins").href("/leads/241/walk-ins");
/// let html = render(&walk_ins.into());
/// assert!(html.contains(r#"<a data-slot="pips-meter" href="/leads/241/walk-ins" aria-label="3 walk-ins">"#));
/// assert_eq!(html.matches("data-lit").count(), 3);
/// assert!(html.contains(r#"<span data-slot="pips-count" aria-hidden="true">3 walk-ins</span>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Pips {
    el: Element,
    lit: u32,
    of: u32,
    label: String,
    glyph: Icon,
    href: Option<Href>,
    end: Option<Node>,
}

impl Pips {
    /// `lit` marks lit out of `of` (at most 12 are drawn; more lit than drawn lights them all),
    /// then `label`, the count in words ("3 walk-ins").
    pub fn new(lit: u32, of: u32, label: impl Into<String>) -> Self {
        Self {
            el: el("div").slot("pips").uses(Uses::RECORD_PARTS),
            lit,
            of,
            label: label.into(),
            glyph: icons::FLAME,
            href: None,
            end: None,
        }
    }

    /// Draws each mark as `glyph` in place of a flame.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.glyph = glyph;
        self
    }

    /// Makes the marks a link to `href`, named by the words.
    pub fn href(mut self, href: impl Into<Href>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Puts `node` after the words: the button that adds one.
    pub fn end(mut self, node: impl Into<Node>) -> Self {
        self.end = Some(node.into());
        self
    }

    fn into_node(self) -> Node {
        let of = self.of.min(12);
        let marks: Vec<Element> = (0..of)
            .map(|at| {
                el("svg")
                    .slot("icon")
                    .attr("viewBox", self.glyph.view_box())
                    .attr("aria-hidden", "true")
                    .flag("data-lit", at < self.lit)
                    .child(Node::Static(self.glyph.shapes()))
            })
            .collect();
        let linked = self.href.is_some();
        let meter = match self.href {
            Some(href) => el("a")
                .slot("pips-meter")
                .href(href)
                .attr("aria-label", self.label.clone()),
            None => el("span").slot("pips-meter").attr("aria-hidden", "true"),
        };
        self.el
            .children((
                meter.child(marks),
                el("span")
                    .slot("pips-count")
                    .attr_opt("aria-hidden", linked.then_some("true"))
                    .child(self.label),
                self.end.map(|end| el("span").slot("pips-end").child(end)),
            ))
            .into()
    }
}

root_methods!(Pips);
into_node!(Pips);
