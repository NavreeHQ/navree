//! TagChips: a record's tags as small tinted chips, and a chip that opens a form to add one. No
//! script: the form opens in a `<details>` element.

use std::borrow::Cow;

use super::tone::Tone;
use super::{icon, root_methods};
use crate::icons;
use crate::node::{Element, Node, Uses, el, into_node};

/// A record's tags as small chips, each tinted in its tone ("IELTS 7+" in blue, "Scholarship"
/// in pink), and at the end a chip in the link colour that opens a form to add one ("+ Add
/// tag", tinted blue). The form opens under the chips with no script: the add chip is the summary of a
/// `<details>` element, and the form is what it shows. The chips are a list named by its label.
///
/// ```
/// use navree_ui::{Button, TagChips, Tone, render};
///
/// let tags = TagChips::new("Tags")
///     .tag("IELTS 7+", Tone::named("blue"))
///     .tag("Scholarship", Tone::named("pink"))
///     .add("Add tag", Button::primary("Add").submit());
/// let html = render(&tags.into());
/// assert!(html.contains(r#"<span data-slot="tag-chip" data-tone="blue">IELTS 7+</span>"#));
/// assert!(html.contains(r#"<details data-slot="tag-chips-add"><summary data-slot="tag-chip" data-tone="blue" data-add>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct TagChips {
    el: Element,
    tags: Vec<(Node, Tone)>,
    add: Option<(Node, Node)>,
}

impl TagChips {
    /// No tags yet, the list named `label` for assistive technology.
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            el: el("ul")
                .slot("tag-chips")
                .attr("aria-label", label.into())
                .uses(Uses::SIDE_PARTS),
            tags: Vec::new(),
            add: None,
        }
    }

    /// Adds a tag reading `text`, tinted in `tone`. [`Tone::Neutral`] tints it grey.
    pub fn tag(mut self, text: impl Into<Node>, tone: Tone) -> Self {
        self.tags.push((text.into(), tone));
        self
    }

    /// Ends the chips with one reading `label` that opens `form` under them: the form that adds
    /// a tag, often a [`FormView`](crate::FormView) or a small form of your own.
    pub fn add(mut self, label: impl Into<Node>, form: impl Into<Node>) -> Self {
        self.add = Some((label.into(), form.into()));
        self
    }

    fn into_node(self) -> Node {
        let tags: Vec<Element> = self
            .tags
            .into_iter()
            .map(|(text, tone)| {
                el("li").child(
                    el("span")
                        .slot("tag-chip")
                        .attr("data-tone", tone.value().unwrap_or("gray"))
                        .child(text),
                )
            })
            .collect();
        let add = self.add.map(|(label, form)| {
            el("li").slot("tag-chips-more").child(
                el("details").slot("tag-chips-add").children((
                    el("summary")
                        .slot("tag-chip")
                        .attr("data-tone", "blue")
                        .flag("data-add", true)
                        .children((icon(icons::PLUS), label)),
                    el("div").slot("tag-chips-form").child(form),
                )),
            )
        });
        self.el.children((tags, add)).into()
    }
}

root_methods!(TagChips);
into_node!(TagChips);
