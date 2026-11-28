//! OptionCards: one choice of a few as cards in a form, one real radio per card and the card
//! its label, so the choice posts with its form and works with no script.

use super::icon;
use crate::icons::Icon;
use crate::node::{Element, Node, Uses, el, into_node};

/// How an [`OptionCards`] field lays its cards out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OptionCardsLayout {
    /// Tiles side by side, as many as fit, each with its icon on top and its title under it:
    /// the default.
    #[default]
    Tiles,
    /// Rows one under another, each led by a radio ring and ended by a badge or an amount.
    Rows,
}

/// One card of an [`OptionCards`] field.
#[derive(Clone, Debug)]
#[must_use]
pub struct OptionCard {
    value: String,
    title: Node,
    description: Option<Node>,
    icon: Option<Icon>,
    badge: Option<Node>,
    amount: Option<(Node, Option<Node>)>,
    disabled: bool,
}

impl OptionCard {
    /// A card that posts `value` and is titled `title`.
    pub fn new(value: impl Into<String>, title: impl Into<Node>) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            description: None,
            icon: None,
            badge: None,
            amount: None,
            disabled: false,
        }
    }

    /// A muted line under the title.
    pub fn description(mut self, description: impl Into<Node>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon before the title: on top of it in tiles, at the start of the card in rows.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// A badge at the end of the card.
    pub fn badge(mut self, badge: impl Into<Node>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// An amount at the end of the card, in the mono face, with a muted `unit` under it.
    pub fn amount(mut self, amount: impl Into<Node>, unit: Option<Node>) -> Self {
        self.amount = Some((amount.into(), unit));
        self
    }

    /// Disables the card.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The value the card posts.
    pub(crate) fn value(&self) -> &str {
        &self.value
    }
}

/// One choice of a few as cards, in a form: a `fieldset` of native radios, each inside the card
/// that is its label. The browser's keys, the posted value and a form drawn again with what was
/// posted are the radios'; the cards need no script.
///
/// ```
/// use navree_ui::{OptionCard, OptionCards, OptionCardsLayout, render};
///
/// let field = OptionCards::new("period", "Billing period")
///     .layout(OptionCardsLayout::Rows)
///     .cards([
///         OptionCard::new("month", "Monthly").description("Pay each month"),
///         OptionCard::new("year", "Yearly").description("Pay each year"),
///     ])
///     .selected("year");
/// let html = render(&field.into());
/// assert!(html.contains(r#"type="radio" name="period" value="year" checked"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct OptionCards {
    el: Element,
    name: String,
    legend: Node,
    cards: Vec<OptionCard>,
    selected: Option<String>,
    required: bool,
    invalid: bool,
    described_by: Option<String>,
    layout: OptionCardsLayout,
}

impl OptionCards {
    /// A field posting as `name`, described by `legend`. Its styles are in a sheet of their
    /// own, linked by a page that draws one.
    pub fn new(name: impl Into<String>, legend: impl Into<Node>) -> Self {
        Self {
            el: el("fieldset").slot("option-cards").uses(Uses::OPTION_CARDS),
            name: name.into(),
            legend: legend.into(),
            cards: Vec::new(),
            selected: None,
            required: false,
            invalid: false,
            described_by: None,
            layout: OptionCardsLayout::Tiles,
        }
    }

    /// Adds a card.
    pub fn card(mut self, card: OptionCard) -> Self {
        self.cards.push(card);
        self
    }

    /// Adds cards.
    pub fn cards(mut self, cards: impl IntoIterator<Item = OptionCard>) -> Self {
        self.cards.extend(cards);
        self
    }

    /// Sets the chosen value.
    pub fn selected(mut self, value: impl Into<String>) -> Self {
        self.selected = Some(value.into());
        self
    }

    /// Requires a choice.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Marks the field as refused, for assistive technology.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Names the elements (by id, separated by spaces) that describe the field: its help and
    /// its error.
    pub fn described_by(mut self, ids: impl Into<String>) -> Self {
        self.described_by = Some(ids.into());
        self
    }

    /// Sets the layout. [`OptionCardsLayout::Tiles`], the default, writes nothing.
    pub fn layout(mut self, layout: OptionCardsLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Disables every card.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.el = self.el.flag("disabled", disabled);
        self
    }

    fn into_node(self) -> Node {
        let rows = self.layout == OptionCardsLayout::Rows;
        let (name, selected, required) = (self.name, self.selected, self.required);
        let mut chosen = false;
        let cards: Vec<Element> = self
            .cards
            .into_iter()
            .map(|card| {
                // Only the first card named is on, as in a radio group.
                let on = !chosen && selected.as_deref() == Some(card.value());
                chosen |= on;
                let input = el("input")
                    .slot("option-input")
                    .attr("type", "radio")
                    .attr("name", name.clone())
                    .attr("value", card.value.clone())
                    .flag("checked", on)
                    .flag("required", required)
                    .flag("disabled", card.disabled);
                let body = el("span")
                    .slot("option-body")
                    .child(el("span").slot("option-title").child(card.title))
                    .child(
                        card.description
                            .map(|text| el("span").slot("option-description").child(text)),
                    );
                el("label")
                    .slot("option-card")
                    .child(input)
                    .child(
                        card.icon
                            .map(|glyph| el("span").slot("option-icon").child(icon(glyph))),
                    )
                    .child(body)
                    .child(
                        card.badge
                            .map(|badge| el("span").slot("option-badge").child(badge)),
                    )
                    .child(card.amount.map(|(amount, unit)| {
                        el("span")
                            .slot("option-amount")
                            .child(el("span").slot("option-price").child(amount))
                            .child(unit.map(|unit| el("span").slot("option-unit").child(unit)))
                    }))
            })
            .collect();
        self.el
            .attr_opt("data-layout", rows.then_some("rows"))
            .attr_opt("aria-describedby", self.described_by)
            .flag("data-invalid", self.invalid)
            .child(el("legend").slot("field-legend").child(self.legend))
            .child(el("div").slot("option-list").child(cards))
            .into()
    }
}

super::root_methods!(OptionCards);
into_node!(OptionCards);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render;

    fn field() -> OptionCards {
        OptionCards::new("plan", "Plan").cards([
            OptionCard::new("a", "A").description("First"),
            OptionCard::new("b", "B")
                .badge("New")
                .amount("₹10", Some("a month".into())),
        ])
    }

    #[test]
    fn each_card_is_a_label_with_one_real_radio() {
        let out = render(&field().selected("b").into());
        assert_eq!(
            out.matches(r#"<label data-slot="option-card">"#).count(),
            2,
            "{out}"
        );
        assert_eq!(
            out.matches(r#"type="radio" name="plan""#).count(),
            2,
            "{out}"
        );
        assert!(out.contains(r#"value="b" checked"#), "{out}");
        assert!(!out.contains(r#"value="a" checked"#), "{out}");
        assert!(out.starts_with(r#"<fieldset data-slot="option-cards"><legend data-slot="field-legend">Plan</legend>"#), "{out}");
    }

    #[test]
    fn the_rows_layout_the_refusal_and_the_description_are_attributes() {
        let out = render(
            &field()
                .layout(OptionCardsLayout::Rows)
                .invalid(true)
                .required()
                .described_by("plan-error")
                .into(),
        );
        assert!(out.contains(r#"data-layout="rows""#), "{out}");
        assert!(out.contains(r#"aria-describedby="plan-error""#), "{out}");
        assert!(out.contains("data-invalid"), "{out}");
        assert_eq!(out.matches("required").count(), 2, "{out}");
    }

    #[test]
    fn only_the_first_of_two_cards_with_one_value_is_on_and_text_is_escaped() {
        let out = render(
            &OptionCards::new("p", "<b>")
                .cards([OptionCard::new("x", "<i>"), OptionCard::new("x", "<u>")])
                .selected("x")
                .into(),
        );
        assert_eq!(out.matches("checked").count(), 1, "{out}");
        assert!(!out.contains("<i>") && !out.contains("<b>"), "{out}");
    }

    #[test]
    fn the_styles_come_with_a_sheet_of_their_own() {
        let node: Node = field().into();
        assert!(crate::render::measure(&node).uses.has(Uses::OPTION_CARDS));
    }
}
