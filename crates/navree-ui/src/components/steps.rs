//! Steps: the journey a record has made, drawn as a track of marks joined by lines, with a
//! node at its end such as the record's status. No script.

use std::borrow::Cow;

use super::{icon, root_methods};
use crate::flow::{Step, StepState, StepperLabels};
use crate::icons;
use crate::node::{Element, Node, Uses, el, into_node};

/// The journey a record has made through its stages, under a record's header: each stage a
/// mark (a tick when done, a ring with a dot at the current one, its number ahead) and its name
/// with a short caption, the marks joined by lines that turn the success colour once done, and
/// a node at the end, such as the record's status in a [`SelectMenu`](crate::SelectMenu). A
/// track longer than its place scrolls sideways. Give it to
/// [`AppPage::steps`](crate::AppPage::steps) to draw it inside a record's header, under a
/// hairline, or put it anywhere on its own.
///
/// Each step is a [`Step`]: [`done`](Step::done), [`current`](Step::current) or ahead, with a
/// [`caption`](Step::caption) and, for a step that opens what was recorded for it, an
/// [`href`](Step::href). A screen reader hears each step's state in words, and the current step
/// is `aria-current="step"`.
///
/// ```
/// use navree_ui::{Step, Steps, render};
///
/// let journey = Steps::new("Journey")
///     .step(Step::new("Lead").caption("Assigned 21 Nov").done().href("/leads/241/stages/lead"))
///     .step(Step::new("Admission").caption("Offer received").current())
///     .step(Step::new("Visa").caption("Not started"));
/// let html = render(&journey.into());
/// assert!(html.contains(r#"<ol data-slot="steps-track" aria-label="Journey">"#));
/// assert!(html.contains(r#"data-state="current" aria-current="step""#));
/// assert!(html.contains(r#"<span data-slot="steps-mark" aria-hidden="true">3</span>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Steps {
    el: Element,
    label: Cow<'static, str>,
    steps: Vec<Step>,
    end: Option<Node>,
    labels: StepperLabels,
}

impl Steps {
    /// An empty track, named `label` for assistive technology ("Journey").
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            el: el("div").slot("steps").uses(Uses::RECORD_PARTS),
            label: label.into(),
            steps: Vec::new(),
            end: None,
            labels: StepperLabels::default(),
        }
    }

    /// Adds a step.
    pub fn step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    /// Adds steps.
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step>) -> Self {
        self.steps.extend(steps);
        self
    }

    /// Puts `node` at the end of the track, after a gap: the record's status in a
    /// [`SelectMenu`](crate::SelectMenu).
    pub fn end(mut self, node: impl Into<Node>) -> Self {
        self.end = Some(node.into());
        self
    }

    /// The words a screen reader hears for a done and for the current step, in the page's
    /// language: "completed" and "current step" by default. Only `done` and `current` are read.
    pub fn labels(mut self, labels: StepperLabels) -> Self {
        self.labels = labels;
        self
    }

    fn into_node(self) -> Node {
        let labels = &self.labels;
        let items: Vec<Element> = self
            .steps
            .into_iter()
            .enumerate()
            .map(|(at, step)| item(at, step.into_track(), labels))
            .collect();
        self.el
            .children((
                el("ol")
                    .slot("steps-track")
                    .attr("aria-label", self.label)
                    .child(items),
                self.end.map(|end| el("div").slot("steps-end").child(end)),
            ))
            .into()
    }
}

/// One step of the track: its mark and its words, in a link when it has one.
fn item(at: usize, step: crate::flow::TrackStep, labels: &StepperLabels) -> Element {
    let state = match step.state {
        Some(StepState::Done) => StepState::Done,
        Some(StepState::Current) => StepState::Current,
        _ => StepState::Upcoming,
    };
    let mark: Node = match state {
        StepState::Done => icon(icons::CHECK),
        StepState::Current => Node::Empty,
        _ => Node::from(i64::from(
            step.number
                .unwrap_or_else(|| u32::try_from(at + 1).unwrap_or(u32::MAX)),
        )),
    };
    let words = match state {
        StepState::Done => Some(labels.done.clone()),
        StepState::Current => Some(labels.current.clone()),
        _ => None,
    };
    let body = (
        el("span")
            .slot("steps-mark")
            .attr("aria-hidden", "true")
            .child(mark),
        el("span").slot("steps-text").children((
            el("span").slot("steps-label").child(step.title),
            words.map(|words| {
                el("span")
                    .attr("data-ui-sr", "")
                    .child(Node::from(format!(" ({words})")))
            }),
            step.caption
                .map(|caption| el("span").slot("steps-caption").child(caption)),
        )),
    );
    let content: Node = match step.href {
        Some(href) => el("a").slot("steps-link").href(href).children(body).into(),
        None => Node::list(body),
    };
    el("li")
        .slot("steps-item")
        .attr("data-state", state.as_str())
        .attr_opt(
            "aria-current",
            (state == StepState::Current).then_some("step"),
        )
        .child(content)
}

root_methods!(Steps);
into_node!(Steps);
