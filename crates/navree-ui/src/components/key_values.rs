//! KeyValues: a muted key and its value on each row, drawn as an HTML description list
//! (`dl`, `dt`, `dd`), so a screen reader hears the pairs as pairs.

use super::Spacing;
use crate::node::{Element, Node, Uses, el, into_node};

/// How a [`KeyValues`] list looks. Each look changes several values together: the rhythm of
/// the rows, their lines and the size of the text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeyValuesVariant {
    /// Rows spaced apart with no line between them, in the label's size: the default.
    #[default]
    Plain,
    /// A hairline between the rows and none after the last, each row padded on both sides.
    Divided,
    /// The body's size, with a total row set apart by a line above it ([`KeyValue::total`]),
    /// and a muted line under a key ([`KeyValue::note`]): a breakdown of a price.
    Summary,
}

/// The colour of the keys of a [`KeyValues`] list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeyColor {
    /// The muted text colour: the default.
    #[default]
    Muted,
    /// The page's text colour, as the value is, with a note under it still muted.
    Text,
}

/// One row of a [`KeyValues`] list: a key and its value.
#[derive(Clone, Debug)]
#[must_use]
pub struct KeyValue {
    key: Node,
    value: Node,
    note: Option<Node>,
    mono: bool,
    total: bool,
}

impl KeyValue {
    /// A row of `key` and `value`. The value can be anything a page draws: text, a badge, a
    /// link, a copy field.
    pub fn new(key: impl Into<Node>, value: impl Into<Node>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            note: None,
            mono: false,
            total: false,
        }
    }

    /// Draws the value in the mono face: an id, a count, an amount.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// A muted line under the key, a step smaller than it.
    pub fn note(mut self, note: impl Into<Node>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Makes this the total: bold, in the text colour, and in a [`KeyValuesVariant::Summary`]
    /// list set apart by a line above it.
    pub fn total(mut self) -> Self {
        self.total = true;
        self
    }

    fn into_node(self) -> Node {
        let key = el("dt").slot("key").child(self.key).child(
            self.note
                .map(|note| el("span").slot("key-note").child(note)),
        );
        el("div")
            .slot("key-value")
            .flag("data-total", self.total)
            .child(key)
            .child(
                el("dd")
                    .slot("value")
                    .flag("data-mono", self.mono)
                    .child(self.value),
            )
            .into()
    }
}

/// A list of keys and values.
///
/// The value sits at the end of the row, beside a key that keeps its own width.
///
/// ```
/// use navree_ui::{KeyValue, KeyValues, KeyValuesVariant, Spacing, render};
///
/// let list = KeyValues::new()
///     .variant(KeyValuesVariant::Divided)
///     .spacing(Spacing::Px8)
///     .row(KeyValue::new("Plan", "Team"))
///     .row(KeyValue::new("Seats", "12").mono());
/// let html = render(&list.into());
/// assert!(html.starts_with(r#"<dl data-slot="key-values" data-variant="divided" data-rows="8">"#));
/// assert!(html.contains(r#"<dd data-slot="value" data-mono>12</dd>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct KeyValues {
    el: Element,
    rows: Vec<KeyValue>,
}

impl KeyValues {
    /// An empty list. Its styles are in a sheet of their own, linked by a page that draws
    /// one.
    pub fn new() -> Self {
        Self {
            el: el("dl").slot("key-values").uses(Uses::KEY_VALUES),
            rows: Vec::new(),
        }
    }

    /// Adds a row.
    pub fn row(mut self, row: KeyValue) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds rows.
    pub fn rows(mut self, rows: impl IntoIterator<Item = KeyValue>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Sets the look. [`KeyValuesVariant::Plain`], the default, writes nothing.
    pub fn variant(mut self, variant: KeyValuesVariant) -> Self {
        self.el = self.el.attr_opt(
            "data-variant",
            match variant {
                KeyValuesVariant::Plain => None,
                KeyValuesVariant::Divided => Some("divided"),
                KeyValuesVariant::Summary => Some("summary"),
            },
        );
        self
    }

    /// Sets the distance between rows: the gap that spaces them in a plain or a summary
    /// list, the padding above and below a row in a divided one. The default is 8 px, and
    /// 10 px in a summary.
    pub fn spacing(mut self, spacing: Spacing) -> Self {
        self.el = self.el.attr("data-rows", spacing.step());
        self
    }

    /// Sets the gap between a key and its value, 12 px by default.
    pub fn gap(mut self, gap: Spacing) -> Self {
        self.el = self.el.attr("data-between", gap.step());
        self
    }

    /// Sets the space between a summary's total row and its line, as the rows' own by
    /// default.
    pub fn total_spacing(mut self, spacing: Spacing) -> Self {
        self.el = self.el.attr("data-total-space", spacing.step());
        self
    }

    /// Sets the colour of the keys. [`KeyColor::Muted`], the default, writes nothing.
    pub fn key_color(mut self, color: KeyColor) -> Self {
        self.el = self.el.attr_opt(
            "data-keys",
            match color {
                KeyColor::Muted => None,
                KeyColor::Text => Some("text"),
            },
        );
        self
    }

    /// Puts each value right after its key, in place of the end of the row.
    pub fn values_beside(mut self) -> Self {
        self.el = self.el.attr("data-values", "beside");
        self
    }

    /// Stacks each key above its value in a grid of `cols` equal columns (1 to 4; values
    /// outside that range clamp to it) from 768 px wide, and one column on phones.
    ///
    /// ```
    /// use navree_ui::{KeyValue, KeyValues, render};
    ///
    /// let details = KeyValues::new()
    ///     .stacked(3)
    ///     .row(KeyValue::new("Owner", "Ananya Sharma"))
    ///     .row(KeyValue::new("Region", "Mumbai"))
    ///     .row(KeyValue::new("Renewal", "2026-09-01"));
    /// assert!(render(&details.into()).starts_with(r#"<dl data-slot="key-values" data-stacked="3">"#));
    /// ```
    pub fn stacked(mut self, cols: u8) -> Self {
        let cols = match cols.clamp(1, 4) {
            1 => "1",
            2 => "2",
            3 => "3",
            _ => "4",
        };
        self.el = self.el.attr("data-stacked", cols);
        self
    }

    /// Draws the total row of a summary a step larger than the rows.
    pub fn large_total(mut self) -> Self {
        self.el = self.el.attr("data-total-size", "large");
        self
    }

    /// Draws the line above the total row of a summary in the stronger line colour.
    pub fn strong_total_line(mut self) -> Self {
        self.el = self.el.attr("data-total-line", "strong");
        self
    }

    fn into_node(self) -> Node {
        self.el.child(self.rows).into()
    }
}

impl Default for KeyValues {
    fn default() -> Self {
        Self::new()
    }
}

super::root_methods!(KeyValues);
into_node!(KeyValue, KeyValues);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render;

    fn html(list: KeyValues) -> String {
        render(&list.into())
    }

    #[test]
    fn a_plain_list_is_a_description_list_with_nothing_else_written() {
        let out = html(
            KeyValues::new()
                .row(KeyValue::new("Plan", "Team"))
                .row(KeyValue::new("Seats", "12")),
        );
        assert_eq!(
            out,
            concat!(
                r#"<dl data-slot="key-values">"#,
                r#"<div data-slot="key-value"><dt data-slot="key">Plan</dt><dd data-slot="value">Team</dd></div>"#,
                r#"<div data-slot="key-value"><dt data-slot="key">Seats</dt><dd data-slot="value">12</dd></div>"#,
                "</dl>"
            )
        );
    }

    #[test]
    fn the_divided_look_and_its_steps_are_attributes() {
        let out = html(
            KeyValues::new()
                .variant(KeyValuesVariant::Divided)
                .spacing(Spacing::Px7)
                .gap(Spacing::Px16)
                .row(KeyValue::new("Node", "n-1")),
        );
        assert!(
            out.starts_with(
                r#"<dl data-slot="key-values" data-variant="divided" data-rows="7" data-between="16">"#
            ),
            "{out}"
        );
    }

    #[test]
    fn a_summary_has_a_total_and_a_note_under_a_key() {
        let out = html(
            KeyValues::new()
                .variant(KeyValuesVariant::Summary)
                .key_color(KeyColor::Text)
                .total_spacing(Spacing::Px14)
                .large_total()
                .strong_total_line()
                .row(
                    KeyValue::new("Seats", "₹1,200")
                        .note("8 seats at ₹150")
                        .mono(),
                )
                .row(KeyValue::new("Total", "₹1,416").total().mono()),
        );
        assert!(out.contains(r#"data-variant="summary""#), "{out}");
        assert!(out.contains(r#"data-keys="text""#), "{out}");
        assert!(out.contains(r#"data-total-space="14""#), "{out}");
        assert!(out.contains(r#"data-total-size="large""#), "{out}");
        assert!(out.contains(r#"data-total-line="strong""#), "{out}");
        assert!(
            out.contains(
                r#"<dt data-slot="key">Seats<span data-slot="key-note">8 seats at ₹150</span></dt>"#
            ),
            "{out}"
        );
        assert!(
            out.contains(r#"<div data-slot="key-value" data-total>"#),
            "{out}"
        );
    }

    #[test]
    fn a_value_can_be_any_node_and_text_is_escaped() {
        let out = html(
            KeyValues::new()
                .values_beside()
                .row(KeyValue::new("<b>", crate::Badge::new("Active"))),
        );
        assert!(out.contains(r#"data-values="beside""#), "{out}");
        assert!(out.contains("&lt;b&gt;"), "{out}");
        assert!(out.contains(r#"<span data-slot="badge""#), "{out}");
    }

    #[test]
    fn a_list_links_its_own_sheet_and_no_script() {
        let node: Node = KeyValues::new().row(KeyValue::new("a", "b")).into();
        let uses = crate::render::measure(&node).uses;
        assert!(uses.has(Uses::KEY_VALUES));
        assert!(!uses.has(Uses::CORE));
    }

    #[test]
    fn stacked_clamps_columns_to_one_through_four() {
        assert!(html(KeyValues::new().stacked(0)).contains(r#"data-stacked="1""#));
        assert!(html(KeyValues::new().stacked(1)).contains(r#"data-stacked="1""#));
        assert!(html(KeyValues::new().stacked(2)).contains(r#"data-stacked="2""#));
        assert!(html(KeyValues::new().stacked(3)).contains(r#"data-stacked="3""#));
        assert!(html(KeyValues::new().stacked(4)).contains(r#"data-stacked="4""#));
        assert!(html(KeyValues::new().stacked(9)).contains(r#"data-stacked="4""#));
    }
}
