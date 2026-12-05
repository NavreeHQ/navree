//! Radial: a percentage drawn as a ring with the figure in its middle. No script: the ring is a
//! small inline drawing whose length the page writes.

use super::tone::Tone;
use super::{Size, root_methods};
use crate::node::{Element, Node, Uses, el, into_node};

/// A percentage drawn as a ring that fills clockwise from the top, with the figure in its
/// middle: how complete a profile is. It is a `progressbar` named by its label, its value
/// between 0 and 100. The ring is drawn in its [tone](Self::tone) (the accent without one) on a
/// track of the theme's line colour, at one of four [sizes](Self::size): 24 px, 36 px, 48 px
/// (the default) and 96 px, the last three following the theme's large control.
///
/// ```
/// use navree_ui::{Radial, Tone, render};
///
/// let profile = Radial::new(86, "Profile complete").tone(Tone::Success);
/// let html = render(&profile.into());
/// assert!(html.contains(r#"role="progressbar" aria-label="Profile complete" aria-valuenow="86""#));
/// assert!(html.contains(r#"stroke-dasharray="86 100""#));
/// assert!(html.contains(r#"<span data-slot="radial-value">86%</span>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Radial {
    el: Element,
    percent: u32,
    label: String,
    tone: Tone,
    size: Size,
}

impl Radial {
    /// A ring `percent` full (more than 100 draws a full ring), named `label`.
    pub fn new(percent: u32, label: impl Into<String>) -> Self {
        Self {
            el: el("div").slot("radial").uses(Uses::SIDE_PARTS),
            percent: percent.min(100),
            label: label.into(),
            tone: Tone::Neutral,
            size: Size::Md,
        }
    }

    /// Draws the ring in `tone`.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the size: [`Size::Xs`] 24 px, [`Size::Sm`] 36 px, [`Size::Md`] 48 px (the default)
    /// or [`Size::Lg`] 96 px.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    fn into_node(self) -> Node {
        // The circle's length is 100, so the dash is the percentage itself.
        let circle = |slot: &'static str| {
            el("circle")
                .slot(slot)
                .attr("cx", 18_i64)
                .attr("cy", 18_i64)
                .attr("r", "15.9155")
        };
        let bar = circle("radial-bar").attr("stroke-dasharray", format!("{} 100", self.percent));
        self.el
            .attr("role", "progressbar")
            .attr("aria-label", self.label)
            .attr("aria-valuenow", i64::from(self.percent))
            .attr("aria-valuemin", 0_i64)
            .attr("aria-valuemax", 100_i64)
            .attr_opt("data-tone", self.tone.value())
            .attr_opt("data-size", self.size.as_str())
            .flag("data-empty", self.percent == 0)
            .children((
                el("svg")
                    .attr("viewBox", "0 0 36 36")
                    .attr("aria-hidden", "true")
                    .children((circle("radial-track"), bar)),
                el("span")
                    .slot("radial-value")
                    .child(format!("{}%", self.percent)),
            ))
            .into()
    }
}

root_methods!(Radial);
into_node!(Radial);
