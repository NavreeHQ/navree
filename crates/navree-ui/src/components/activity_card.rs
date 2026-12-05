//! ActivityCard, SystemRow and ActivityStream: a record's activity as a stream of cards, one
//! entry each (a note, a call, a follow-up, a payment), with quiet rows for what the system
//! did and labelled lines between the days.

use super::actions::Button;
use super::display::{Badge, Separator};
use super::dropdown::DropdownMenu;
use super::file_rows::FileRows;
use super::recording::Recording;
use super::tone::{Meta, Tone};
use super::{PopupAlign, Size, icon, root_methods};
use crate::icons::{self, Icon};
use crate::node::{Element, Node, Uses, el, into_node};

/// One entry of a record's activity, as a card: a round icon in the entry kind's tone, then
/// who did what, when, and the entry's own parts in a fixed order: a title, meta facts, a
/// call's outcome, the text, a quote, a recording, a change from one stage to another, files,
/// and a foot with a due date and buttons. Each part shows only when given.
///
/// ```
/// use navree_ui::{ActivityCard, Badge, Button, DropdownMenu, MenuItem, Size, Tone, icons, render};
///
/// let card = ActivityCard::new("Imran Qureshi", "scheduled a follow-up")
///     .icon(icons::CALENDAR_PLUS)
///     .tone(Tone::named("orange"))
///     .time("10:20 AM")
///     .menu(
///         DropdownMenu::icon("follow-up-7-menu", icons::ELLIPSIS_VERTICAL, "Follow-up actions")
///             .item(MenuItem::link("Edit", "/follow-ups/7/edit")),
///     )
///     .title("Call Navdeep and his father to confirm the deposit")
///     .foot(
///         Some(Badge::new("Due tomorrow, 11:00 AM").tone(Tone::named("orange")).into()),
///         vec![Button::new("Mark done").size(Size::Xs).into()],
///     );
/// let html = render(&card.into());
/// assert!(html.starts_with(r#"<article data-slot="activity-card" data-tone="orange">"#));
/// assert!(html.contains(r#"<span data-slot="activity-card-actor">Imran Qureshi</span> scheduled a follow-up"#));
/// assert!(html.contains(r#"<p data-slot="activity-card-title">Call Navdeep"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct ActivityCard {
    el: Element,
    actor: Node,
    verb: Node,
    icon: Option<Icon>,
    tag: Option<Node>,
    time: Option<Node>,
    datetime: Option<String>,
    pinned: Option<Node>,
    menu: Option<DropdownMenu>,
    title: Option<Node>,
    body: Option<Node>,
    meta: Vec<Meta>,
    call: Option<(Node, Node)>,
    quote: Option<(Node, Node)>,
    recording: Option<Recording>,
    files: Option<FileRows>,
    change: Option<(Badge, Badge)>,
    foot: Option<(Option<Node>, Vec<Node>)>,
}

impl ActivityCard {
    /// An entry reading "`actor` `verb`": "Rohan Mehta added a note".
    pub fn new(actor: impl Into<Node>, verb: impl Into<Node>) -> Self {
        Self {
            el: el("article")
                .slot("activity-card")
                .uses(Uses::ACTIVITY_CARDS),
            actor: actor.into(),
            verb: verb.into(),
            icon: None,
            tag: None,
            time: None,
            datetime: None,
            pinned: None,
            menu: None,
            title: None,
            body: None,
            meta: Vec::new(),
            call: None,
            quote: None,
            recording: None,
            files: None,
            change: None,
            foot: None,
        }
    }

    /// The entry kind's icon, drawn in a round mark before the card's text.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// The entry kind's tone, which colours its round mark: a note yellow, a call green.
    /// [`Tone::Neutral`] leaves it grey.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.el = self.el.attr_opt("data-tone", tone.value());
        self
    }

    /// Names the card for assistive technology: "Follow-up, due tomorrow".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.el = self.el.attr("aria-label", label.into());
        self
    }

    /// Something after the summary, such as a [`Badge`] saying which service a message came
    /// through.
    pub fn tag(mut self, tag: impl Into<Node>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// When it happened, as people read it: "10:05 AM", "19 Nov 2026, 11:20 AM".
    pub fn time(mut self, text: impl Into<Node>) -> Self {
        self.time = Some(text.into());
        self
    }

    /// The moment as a machine reads it ("2026-11-23T10:05"), which draws the time as a
    /// `<time datetime>`. Without it the time is plain text.
    pub fn datetime(mut self, value: impl Into<String>) -> Self {
        self.datetime = Some(value.into());
        self
    }

    /// Marks the entry pinned, with a pin and `label` ("Pinned") before the time.
    pub fn pinned(mut self, label: impl Into<Node>) -> Self {
        self.pinned = Some(label.into());
        self
    }

    /// The entry's menu, opened by the button at the end of its head. A menu from
    /// [`DropdownMenu::icon`] with [`icons::ELLIPSIS_VERTICAL`] draws a kebab button; the
    /// card makes its button extra small and lines the menu up with the card's end.
    pub fn menu(mut self, menu: DropdownMenu) -> Self {
        self.menu = Some(menu);
        self
    }

    /// A line in bold under the head: a task's or a payment's title.
    pub fn title(mut self, text: impl Into<Node>) -> Self {
        self.title = Some(text.into());
        self
    }

    /// The entry's text: a note, a call's summary.
    pub fn body(mut self, text: impl Into<Node>) -> Self {
        self.body = Some(text.into());
        self
    }

    /// Facts in a row under the title, each with an icon: "Assigned to **Rohan Mehta**".
    /// A `<b>` in a fact's text is drawn as its strong part.
    pub fn meta(mut self, items: Vec<Meta>) -> Self {
        self.meta = items;
        self
    }

    /// A call's outcome after a phone icon, then `extra` in a quieter colour after a dot:
    /// "Accepted · Outgoing · 6 min 12 s".
    pub fn call(mut self, outcome: impl Into<Node>, extra: impl Into<Node>) -> Self {
        self.call = Some((outcome.into(), extra.into()));
        self
    }

    /// A message quoted in a tinted block, with `meta` ("Received 10:05 AM") at its end.
    pub fn quote(mut self, text: impl Into<Node>, meta: impl Into<Node>) -> Self {
        self.quote = Some((text.into(), meta.into()));
        self
    }

    /// A call's recording, to play in place.
    pub fn recording(mut self, recording: Recording) -> Self {
        self.recording = Some(recording);
        self
    }

    /// Files the entry carries, as rows.
    pub fn files(mut self, files: FileRows) -> Self {
        self.files = Some(files);
        self
    }

    /// A change from one value to another, an arrow between the two: a stage moved from
    /// "Counselling" to "Admission".
    pub fn change(mut self, from: Badge, to: Badge) -> Self {
        self.change = Some((from, to));
        self
    }

    /// The foot: `start` on the left, such as a due date's [`Badge`], and `actions` on the
    /// right, such as extra small buttons.
    pub fn foot(mut self, start: Option<Node>, actions: Vec<Node>) -> Self {
        self.foot = Some((start, actions));
        self
    }

    /// Draws it with less padding above and below: an entry with one line, such as a stage
    /// change.
    pub fn compact(mut self) -> Self {
        self.el = self.el.flag("data-compact", true);
        self
    }

    fn into_node(self) -> Node {
        let summary = el("p").slot("activity-card-summary").children((
            el("span").slot("activity-card-actor").child(self.actor),
            " ",
            self.verb,
            self.tag.map(|tag| Node::list((" ", tag))),
        ));
        let pin = self.pinned.map(|label| {
            el("span")
                .slot("activity-card-pin")
                .children((icon(icons::PIN), label))
        });
        let time = self.time.map(|text| match self.datetime {
            Some(datetime) => el("time")
                .slot("activity-card-time")
                .attr("datetime", datetime)
                .child(text),
            None => el("span").slot("activity-card-time").child(text),
        });
        let menu = self
            .menu
            .map(|menu| menu.size(Size::Xs).align(PopupAlign::End));
        let head = el("div")
            .slot("activity-card-head")
            .children((summary, pin, time, menu));
        let meta = (!self.meta.is_empty()).then(|| {
            el("ul").slot("activity-card-meta").child(
                self.meta
                    .into_iter()
                    .map(Meta::into_item)
                    .collect::<Vec<_>>(),
            )
        });
        let call = self.call.map(|(outcome, extra)| {
            el("p").slot("activity-card-call").children((
                icon(icons::PHONE),
                outcome,
                el("span")
                    .slot("activity-card-call-extra")
                    .children(("· ", extra)),
            ))
        });
        let quote = self.quote.map(|(text, meta)| {
            el("div").slot("activity-card-quote").children((
                el("p").child(text),
                el("span").slot("activity-card-quote-meta").child(meta),
            ))
        });
        let change = self.change.map(|(from, to)| {
            el("p")
                .slot("activity-card-change")
                .children((from, icon(icons::ARROW_RIGHT), to))
        });
        let foot = self.foot.map(|(start, actions)| {
            el("div").slot("activity-card-foot").children((
                start,
                (!actions.is_empty())
                    .then(|| el("div").slot("activity-card-actions").child(actions)),
            ))
        });
        let main = el("div").slot("activity-card-main").children((
            head,
            self.title
                .map(|text| el("p").slot("activity-card-title").child(text)),
            meta,
            call,
            self.body
                .map(|text| el("p").slot("activity-card-body").child(text)),
            quote,
            self.recording,
            change,
            self.files,
            foot,
        ));
        let kind = self.icon.map(|glyph| {
            el("span")
                .slot("activity-card-kind")
                .attr("aria-hidden", "true")
                .child(icon(glyph))
        });
        self.el.children((kind, main)).into()
    }
}

/// A quiet row in an activity stream for something the system did: an icon, the text, with
/// any `<b>` in it drawn strong, and the time at the end.
///
/// ```
/// use navree_ui::{SystemRow, icons, render, el};
///
/// let row = SystemRow::new(
///     icons::USER_PLUS,
///     el("span").children((el("b").child("Harleen Virk"), " created the lead from a walk-in")),
///     "14 Nov 2026, 10:02 AM",
/// );
/// let html = render(&row.into());
/// assert!(html.starts_with(r#"<p data-slot="system-row">"#));
/// assert!(html.ends_with(r#"<span data-slot="system-row-time">14 Nov 2026, 10:02 AM</span></p>"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct SystemRow {
    el: Element,
    icon: Icon,
    text: Node,
    time: String,
    datetime: Option<String>,
}

impl SystemRow {
    /// A row with `icon`, `text` and `time` as people read it.
    pub fn new(icon: Icon, text: impl Into<Node>, time: impl Into<String>) -> Self {
        Self {
            el: el("p").slot("system-row").uses(Uses::ACTIVITY_CARDS),
            icon,
            text: text.into(),
            time: time.into(),
            datetime: None,
        }
    }

    /// The moment as a machine reads it, which draws the time as a `<time datetime>`.
    pub fn datetime(mut self, value: impl Into<String>) -> Self {
        self.datetime = Some(value.into());
        self
    }

    fn into_node(self) -> Node {
        let time = match self.datetime {
            Some(datetime) => el("time")
                .slot("system-row-time")
                .attr("datetime", datetime)
                .child(self.time),
            None => el("span").slot("system-row-time").child(self.time),
        };
        self.el
            .children((
                icon(self.icon),
                el("span").slot("system-row-text").child(self.text),
                time,
            ))
            .into()
    }
}

/// A record's activity as an ordered list: labelled lines between the days, cards, system
/// rows and, last, a full-width button for older entries.
///
/// ```
/// use navree_ui::{ActivityCard, ActivityStream, Button, Separator, Size, icons, render};
///
/// let stream = ActivityStream::new("Activity")
///     .divider(Separator::labelled("Today").meta("23 Nov 2026"))
///     .card(ActivityCard::new("Rohan Mehta", "added a note").icon(icons::NOTEBOOK_PEN))
///     .more(Button::ghost("Show 14 older").size(Size::Sm).icon_end(icons::CHEVRON_DOWN));
/// let html = render(&stream.into());
/// assert!(html.starts_with(r#"<ol data-slot="activity-stream" aria-label="Activity">"#));
/// assert!(html.contains("data-block"));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct ActivityStream {
    el: Element,
    items: Vec<Node>,
    more: Option<Button>,
}

impl ActivityStream {
    /// An empty stream, labelled `label` for assistive technology.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            el: el("ol")
                .slot("activity-stream")
                .attr("aria-label", label.into())
                .uses(Uses::ACTIVITY_CARDS),
            items: Vec::new(),
            more: None,
        }
    }

    /// Adds a line between entries, such as [`Separator::labelled`] with a day.
    pub fn divider(self, divider: Separator) -> Self {
        self.item("divider", divider)
    }

    /// Adds an entry.
    pub fn card(self, card: ActivityCard) -> Self {
        self.item("card", card)
    }

    /// Adds a row for something the system did.
    pub fn system(self, row: SystemRow) -> Self {
        self.item("system", row)
    }

    /// Ends the stream with `button`, drawn full width: "Show 14 older".
    pub fn more(mut self, button: Button) -> Self {
        self.more = Some(button);
        self
    }

    fn item(mut self, kind: &'static str, node: impl Into<Node>) -> Self {
        self.items.push(
            el("li")
                .slot("activity-stream-item")
                .attr("data-kind", kind)
                .child(node.into())
                .into(),
        );
        self
    }

    fn into_node(self) -> Node {
        let more = self.more.map(|button| {
            el("li")
                .slot("activity-stream-item")
                .attr("data-kind", "more")
                .child(button.block())
        });
        self.el.children((self.items, more)).into()
    }
}

root_methods!(ActivityCard, SystemRow, ActivityStream);
into_node!(ActivityCard, SystemRow, ActivityStream);
