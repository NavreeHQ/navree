//! FilterChips: a row of filter links, each with an optional tone dot, a label and a count,
//! and an optional total at the end. No script: each chip is a plain link.

use std::fmt::Display;

use super::tone::Tone;
use super::{icon, root_methods};
use crate::html::Href;
use crate::icons;
use crate::node::{Element, Node, Uses, el, into_node};

/// One filter chip in a [`FilterChips`] bar: a link to a filtered view, with an optional
/// tone dot, a count and whether it is the active filter.
///
/// ```
/// use navree_ui::{FilterChip, FilterChips, Tone, render};
///
/// let chips = FilterChips::new("Filter by stage")
///     .chip(FilterChip::new("Open", "/deals?stage=open").tone(Tone::Info).count(12).current(true))
///     .chip(FilterChip::new("Won", "/deals?stage=won").tone(Tone::Success).count(8))
///     .total("Total", 20);
/// let html = render(&chips.into());
/// assert!(html.contains(r#"aria-current="true""#));
/// assert!(html.contains(r#"<span data-slot="filter-chip-count">12</span>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct FilterChip {
    label: Node,
    href: Href,
    tone: Tone,
    count: Option<String>,
    current: bool,
    check: bool,
}

impl FilterChip {
    /// A chip reading `label` and linking to `href`.
    pub fn new(label: impl Into<Node>, href: impl Into<Href>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
            tone: Tone::Neutral,
            count: None,
            current: false,
            check: false,
        }
    }

    /// Shows a coloured dot before the label. [`Tone::Neutral`] draws none.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Shows a count after the label.
    pub fn count(mut self, n: impl Display) -> Self {
        self.count = Some(n.to_string());
        self
    }

    /// Marks this chip as the active filter (`aria-current="true"`). `false` writes nothing.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Draws a check before the label while this is the active filter, as the "All" chip of
    /// an activity's filters shows it. A chip that is not current draws none.
    ///
    /// ```
    /// use navree_ui::{FilterChip, render};
    ///
    /// let all = render(&FilterChip::new("All", "?show=all").count(24).current(true).check().into());
    /// assert!(all.contains(r#"<span data-slot="filter-chip-check" aria-hidden="true"><svg"#));
    /// let notes = render(&FilterChip::new("Notes", "?show=notes").check().into());
    /// assert!(!notes.contains("filter-chip-check"));
    /// ```
    pub fn check(mut self) -> Self {
        self.check = true;
        self
    }

    fn into_node(self) -> Node {
        let check = (self.check && self.current).then(|| {
            el("span")
                .slot("filter-chip-check")
                .attr("aria-hidden", "true")
                .child(icon(icons::CHECK))
        });
        el("a")
            .slot("filter-chip")
            .href(self.href)
            .attr_opt("aria-current", self.current.then_some("true"))
            .children((
                check,
                self.tone.value().map(|tone| {
                    el("span")
                        .attr("data-tone", tone)
                        .attr("aria-hidden", "true")
                        .child(el("span").slot("badge-dot"))
                }),
                self.label,
                self.count
                    .map(|count| el("span").slot("filter-chip-count").child(count)),
            ))
            .into()
    }
}

/// A row of filter links (`<nav data-slot="filter-chips">`), with an optional non-link
/// total chip at the end. Its styles are in a sheet of their own, linked only on a page that
/// draws one, with no script.
///
/// ```
/// use navree_ui::{FilterChip, FilterChips, Tone, render};
///
/// let bar = FilterChips::new("Filter by status")
///     .chip(FilterChip::new("Active", "/items?status=active").tone(Tone::Success).count(14))
///     .chip(FilterChip::new("Paused", "/items?status=paused").tone(Tone::Warning).count(3))
///     .total("All", 17);
/// let html = render(&bar.into());
/// assert!(html.starts_with(r#"<nav data-slot="filter-chips" aria-label="Filter by status">"#));
/// assert!(html.contains(r#"<span data-slot="filter-chip" data-total>All<span data-slot="filter-chip-count">17</span></span>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct FilterChips {
    el: Element,
    chips: Vec<FilterChip>,
    total: Option<(Node, String)>,
}

impl FilterChips {
    /// An empty row of filter chips, labelled `label` for assistive technology.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            el: el("nav")
                .slot("filter-chips")
                .attr("aria-label", label.into())
                .uses(Uses::FILTER_CHIPS),
            chips: Vec::new(),
            total: None,
        }
    }

    /// Adds a chip.
    pub fn chip(mut self, chip: FilterChip) -> Self {
        self.chips.push(chip);
        self
    }

    /// Adds chips.
    pub fn chips(mut self, chips: impl IntoIterator<Item = FilterChip>) -> Self {
        self.chips.extend(chips);
        self
    }

    /// Shows a last chip with `label` and `n` that is not a link.
    pub fn total(mut self, label: impl Into<Node>, n: impl Display) -> Self {
        self.total = Some((label.into(), n.to_string()));
        self
    }

    fn into_node(self) -> Node {
        let total = self.total.map(|(label, count)| {
            el("span")
                .slot("filter-chip")
                .flag("data-total", true)
                .children((label, el("span").slot("filter-chip-count").child(count)))
        });
        self.el.children((self.chips, total)).into()
    }
}

root_methods!(FilterChips);
into_node!(FilterChip, FilterChips);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{measure, render};

    #[test]
    fn chips_render_as_nav_links_with_optional_dot_count_current_and_total() {
        let html = render(
            &FilterChips::new("Filter by stage")
                .chip(
                    FilterChip::new("Open", "/deals?stage=open")
                        .tone(Tone::Info)
                        .count(12)
                        .current(true),
                )
                .chip(FilterChip::new("Plain", "/deals?stage=plain"))
                .total("Total", 12)
                .into(),
        );
        assert_eq!(
            html,
            concat!(
                r#"<nav data-slot="filter-chips" aria-label="Filter by stage">"#,
                r#"<a data-slot="filter-chip" href="/deals?stage=open" aria-current="true">"#,
                r#"<span data-tone="info" aria-hidden="true"><span data-slot="badge-dot"></span></span>"#,
                r#"Open<span data-slot="filter-chip-count">12</span></a>"#,
                r#"<a data-slot="filter-chip" href="/deals?stage=plain">Plain</a>"#,
                r#"<span data-slot="filter-chip" data-total>Total<span data-slot="filter-chip-count">12</span></span>"#,
                "</nav>"
            )
        );
    }

    #[test]
    fn neutral_tone_and_false_current_write_nothing_and_urls_are_checked() {
        let html = render(
            &FilterChips::new("Stages")
                .chip(
                    FilterChip::new("<b>Bad</b>", "javascript:alert(1)")
                        .tone(Tone::Neutral)
                        .current(false),
                )
                .into(),
        );
        assert!(html.contains(r##"href="#""##), "{html}");
        assert!(html.contains("&lt;b&gt;Bad&lt;/b&gt;"), "{html}");
        assert!(!html.contains("badge-dot"), "{html}");
        assert!(!html.contains("aria-current"), "{html}");
        assert!(!html.contains("filter-chip-count"), "{html}");
    }

    #[test]
    fn filter_chips_links_its_own_sheet_and_no_script() {
        let node: Node = FilterChips::new("Stages")
            .chip(FilterChip::new("Open", "/deals?stage=open"))
            .into();
        let uses = measure(&node).uses;
        assert!(uses.has(Uses::FILTER_CHIPS));
        assert!(!uses.has(Uses::CORE));
    }
}
