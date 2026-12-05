//! Callout: a band that puts one thing forward, such as the next best action on a record,
//! with its icon, its words and its buttons. No script.

use super::tone::Tone;
use super::{icon, root_methods};
use crate::icons::{self, Icon};
use crate::node::{Element, IntoNodes, Node, Uses, el, into_node};

/// A band that puts one thing forward: an icon in a filled circle of its tone, a small kicker
/// over a bold title and a line of why, and its buttons at the end ("Next best action ·
/// Collect the deposit by 28 Nov · [Send payment link] [Record payment]"). It is tinted in its
/// [tone](Self::tone) (orange by default) with a line of it around, and on a narrow screen the
/// buttons move under the words. It is a `<section>` named by its title.
///
/// ```
/// use navree_ui::{Button, Callout, icons, render};
///
/// let next = Callout::new("Collect the Conestoga deposit of CAD 2,000 by 28 Nov 2026")
///     .kicker("Next best action")
///     .body("Offer received 21 Nov · the seat is held for 5 more days")
///     .icon(icons::ZAP)
///     .actions(Button::primary("Send payment link").post("/leads/241/payment-link"));
/// let html = render(&next.into());
/// assert!(html.starts_with(r#"<section data-slot="callout" data-tone="orange" aria-label="Collect the Conestoga deposit"#));
/// assert!(html.contains(r#"<p data-slot="callout-title">"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Callout {
    el: Element,
    title: String,
    kicker: Option<Node>,
    body: Option<Node>,
    glyph: Icon,
    tone: Tone,
    actions: Vec<Node>,
}

impl Callout {
    /// A callout whose title is `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            el: el("section").slot("callout").uses(Uses::SIDE_PARTS),
            title: title.into(),
            kicker: None,
            body: None,
            glyph: icons::SPARKLES,
            tone: Tone::named("orange"),
            actions: Vec::new(),
        }
    }

    /// The small words over the title, in the tone: what kind of thing it is ("Next best
    /// action").
    pub fn kicker(mut self, text: impl Into<Node>) -> Self {
        self.kicker = Some(text.into());
        self
    }

    /// The quieter line under the title: why.
    pub fn body(mut self, text: impl Into<Node>) -> Self {
        self.body = Some(text.into());
        self
    }

    /// Draws `glyph` in the circle in place of sparkles.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.glyph = glyph;
        self
    }

    /// Tints it in `tone` in place of orange. [`Tone::Neutral`] draws it in grey.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Adds buttons at its end.
    pub fn actions(mut self, actions: impl IntoNodes) -> Self {
        actions.push_into(&mut self.actions);
        self
    }

    fn into_node(self) -> Node {
        let tone = self.tone.value().unwrap_or("gray");
        self.el
            .attr("data-tone", tone)
            .attr("aria-label", self.title.clone())
            .children((
                el("span")
                    .slot("callout-icon")
                    .attr("aria-hidden", "true")
                    .child(icon(self.glyph)),
                el("div").slot("callout-text").children((
                    self.kicker
                        .map(|kicker| el("span").slot("callout-kicker").child(kicker)),
                    el("p").slot("callout-title").child(self.title),
                    self.body
                        .map(|body| el("p").slot("callout-body").child(body)),
                )),
                (!self.actions.is_empty())
                    .then(|| el("div").slot("callout-actions").child(self.actions)),
            ))
            .into()
    }
}

root_methods!(Callout);
into_node!(Callout);
