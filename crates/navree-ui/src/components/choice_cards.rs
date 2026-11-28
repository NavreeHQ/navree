//! ChoiceCards: cards for one choice of a few, each a link or a button, the chosen one drawn
//! as chosen by the server.

use super::{Tone, icon};
use crate::html::Href;
use crate::icons::{self, Icon};
use crate::node::{Element, Node, Uses, el, into_node};

/// How a [`ChoiceCards`] group looks. Each look changes several values together: the cards'
/// corners and padding, how they sit and what marks the chosen one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChoiceCardsVariant {
    /// Compact tiles side by side, each a head row (an index or a badge) over a title and
    /// lines; the chosen one has an accent line and the theme's soft shadow: the default.
    #[default]
    Tile,
    /// Large cards side by side, each led by an icon tile in a tone and ended by a check that
    /// shows on the chosen one.
    Large,
    /// Rows one under another, each led by a radio ring and ended by an amount.
    Row,
    /// A flush list: rows divided by hairlines inside the card that holds them, the chosen one
    /// marked by a bar at its start edge, and a hover.
    List,
}

/// One card of a [`ChoiceCards`] group.
#[derive(Clone, Debug)]
#[must_use]
pub struct ChoiceCard {
    el: Element,
    chosen: bool,
    link: bool,
    title: Node,
    index: Option<Node>,
    badge: Option<Node>,
    lines: Vec<(bool, Node)>,
    icon: Option<(Icon, Tone)>,
    amount: Option<(Node, Option<Node>)>,
}

impl ChoiceCard {
    fn with(el: Element, link: bool, title: Node) -> Self {
        Self {
            el,
            chosen: false,
            link,
            title,
            index: None,
            badge: None,
            lines: Vec::new(),
            icon: None,
            amount: None,
        }
    }

    /// A card that is a link to `href`: choosing it goes to a page. When it is the chosen one
    /// it writes `aria-current="true"`.
    pub fn link(title: impl Into<Node>, href: impl Into<Href>) -> Self {
        Self::with(
            el("a").slot("choice-card").attr("href", href.into()),
            true,
            title.into(),
        )
    }

    /// A card that is a button, for [`Cmd`](crate::Cmd)s run with
    /// [`on`](Self::on), or posted with [`submit`](Self::submit). When it is the chosen one
    /// it writes `aria-pressed="true"`, and `"false"` when it is not.
    pub fn button(title: impl Into<Node>) -> Self {
        Self::with(
            el("button").slot("choice-card").attr("type", "button"),
            false,
            title.into(),
        )
    }

    /// Makes a button card submit its form with `name` and `value`, so a plain form of cards
    /// posts the choice with no script.
    pub fn submit(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        if !self.link {
            self.el.attrs.retain(|attr| attr.name != "type");
            self.el = self
                .el
                .attr("type", "submit")
                .attr("name", name.into())
                .attr("value", value.into());
        }
        self
    }

    /// Whether this is the chosen card. The server says so, from the request, so the page
    /// is drawn right with no script.
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    /// An index or a code in the mono face, led in the head row: `01`, or the id of a case.
    pub fn index(mut self, index: impl Into<Node>) -> Self {
        self.index = Some(index.into());
        self
    }

    /// A badge, ended in the head row: a status or "Recommended".
    pub fn badge(mut self, badge: impl Into<Node>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// A line in the text colour under the title.
    pub fn line(mut self, line: impl Into<Node>) -> Self {
        self.lines.push((false, line.into()));
        self
    }

    /// A muted line under the title.
    pub fn description(mut self, description: impl Into<Node>) -> Self {
        self.lines.push((true, description.into()));
        self
    }

    /// An icon in a tile at the card's start, tinted in `tone`.
    pub fn icon(mut self, glyph: Icon, tone: Tone) -> Self {
        self.icon = Some((glyph, tone));
        self
    }

    /// An amount at the card's end, in the mono face, with a muted `unit` under it.
    pub fn amount(mut self, amount: impl Into<Node>, unit: Option<Node>) -> Self {
        self.amount = Some((amount.into(), unit));
        self
    }

    /// Runs `commands` in the browser when `trigger` happens on the card.
    pub fn on(mut self, trigger: crate::Trigger, commands: impl Into<crate::Commands>) -> Self {
        self.el = self.el.on(trigger, commands);
        self
    }

    /// Sets the card's `id`.
    pub fn id(mut self, id: impl Into<crate::AttrValue>) -> Self {
        self.el = self.el.id(id);
        self
    }

    fn into_node(self, variant: ChoiceCardsVariant) -> Node {
        let title = el("span").slot("choice-title").child(self.title);
        let has_head = self.index.is_some() || self.badge.is_some();
        // With no index the title is in the head row beside the badge; with one it is under it.
        let title_in_head = has_head && self.index.is_none();
        let head = has_head.then(|| {
            el("span")
                .slot("choice-head")
                .child(
                    self.index
                        .map(|index| el("span").slot("choice-index").child(index)),
                )
                .child(title_in_head.then(|| title.clone()))
                .child(
                    self.badge
                        .map(|badge| el("span").slot("choice-badge").child(badge)),
                )
        });
        let lines: Vec<Element> = self
            .lines
            .into_iter()
            .map(|(muted, line)| {
                el("span")
                    .slot(if muted {
                        "choice-description"
                    } else {
                        "choice-line"
                    })
                    .child(line)
            })
            .collect();
        let body = el("span")
            .slot("choice-body")
            .child(head)
            .child((!title_in_head).then_some(title))
            .child(lines);
        let root = if self.link {
            self.el
                .attr_opt("aria-current", self.chosen.then_some("true"))
        } else {
            self.el
                .attr("aria-pressed", if self.chosen { "true" } else { "false" })
        };
        root.child(self.icon.map(|(glyph, tone)| icon_tile(glyph, tone)))
            .child(
                (variant == ChoiceCardsVariant::Row)
                    .then(|| el("span").slot("choice-radio").attr("aria-hidden", "true")),
            )
            .child(body)
            .child(self.amount.map(|(amount, unit)| {
                el("span")
                    .slot("choice-amount")
                    .child(el("span").slot("choice-price").child(amount))
                    .child(unit.map(|unit| el("span").slot("choice-unit").child(unit)))
            }))
            .child((variant == ChoiceCardsVariant::Large).then(|| {
                el("span")
                    .slot("choice-check")
                    .attr("aria-hidden", "true")
                    .child(icon(icons::CHECK))
            }))
            .into()
    }
}

/// An icon tile in a tone.
fn icon_tile(glyph: Icon, tone: Tone) -> Element {
    el("span")
        .slot("choice-icon")
        .attr_opt("data-tone", tone.value())
        .child(icon(glyph))
}

/// A group of [`ChoiceCard`]s, one chosen.
///
/// ```
/// use navree_ui::{ChoiceCard, ChoiceCards, render};
///
/// let group = ChoiceCards::new("Billing period").cards([
///     ChoiceCard::link("Monthly", "/billing?period=month").chosen(true),
///     ChoiceCard::link("Yearly", "/billing?period=year"),
/// ]);
/// let html = render(&group.into());
/// assert!(html.contains(r#"role="group" aria-label="Billing period""#));
/// assert_eq!(html.matches(r#"aria-current="true""#).count(), 1);
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct ChoiceCards {
    el: Element,
    cards: Vec<ChoiceCard>,
    variant: ChoiceCardsVariant,
}

impl ChoiceCards {
    /// A group named `label` for assistive technology. Its styles are in a sheet of their own,
    /// linked by a page that draws one.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            el: el("div")
                .slot("choice-cards")
                .attr("role", "group")
                .attr("aria-label", label.into())
                .uses(Uses::CHOICE_CARDS),
            cards: Vec::new(),
            variant: ChoiceCardsVariant::Tile,
        }
    }

    /// Adds a card.
    pub fn card(mut self, card: ChoiceCard) -> Self {
        self.cards.push(card);
        self
    }

    /// Adds cards.
    pub fn cards(mut self, cards: impl IntoIterator<Item = ChoiceCard>) -> Self {
        self.cards.extend(cards);
        self
    }

    /// Sets the look. [`ChoiceCardsVariant::Tile`], the default, writes nothing.
    pub fn variant(mut self, variant: ChoiceCardsVariant) -> Self {
        self.variant = variant;
        self
    }

    fn into_node(self) -> Node {
        let variant = self.variant;
        self.el
            .attr_opt(
                "data-variant",
                match variant {
                    ChoiceCardsVariant::Tile => None,
                    ChoiceCardsVariant::Large => Some("large"),
                    ChoiceCardsVariant::Row => Some("row"),
                    ChoiceCardsVariant::List => Some("list"),
                },
            )
            .child(
                self.cards
                    .into_iter()
                    .map(|card| card.into_node(variant))
                    .collect::<Vec<_>>(),
            )
            .into()
    }
}

super::root_methods!(ChoiceCards);
into_node!(ChoiceCards);
