//! What the display components share: tones, meta items, a time zone and the
//! words they print.

use std::borrow::Cow;

use super::{Avatar, icon};
use crate::cmd::Cmd;
use crate::html::Href;
use crate::icons::{self, Icon};
use crate::node::{Attr, AttrValue, Node, Uses, el, kept_attr};

/// What a dot, an icon or a badge means by its colour.
///
/// The colour never carries the meaning alone: write what it means in the text
/// beside it. A tone is a `data-tone` attribute and the stylesheet gives it a
/// colour, so no component writes a `style` attribute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Tone {
    /// No colour: the default.
    #[default]
    Neutral,
    /// Something to know.
    Info,
    /// Good news.
    Success,
    /// Needs attention.
    Warning,
    /// Bad news.
    Danger,
    /// A colour the stylesheet names. The sixteen shipped names are the four statuses (`info`,
    /// `success`, `warning`, `danger`), the nine hues (`blue`, `cyan`, `green`, `yellow`,
    /// `orange`, `red`, `pink`, `purple`, `gray`) and their three aliases (`rose`, `violet`,
    /// `slate`), each themed through [`Tones`](crate::theme::Tones); an app can also add its own
    /// as `[data-tone=brand]{--tone:#7c5cff}`. A name that is not lowercase letters, digits and
    /// hyphens, at most 32 long, is neutral.
    Named(&'static str),
}

impl Tone {
    /// The colour called `name` in the stylesheet.
    ///
    /// Shipped names: `blue`, `cyan`, `green`, `yellow`, `orange`, `red`, `pink`, `rose`,
    /// `purple`, `violet`, `gray`, `slate`, `info`, `success`, `warning`, `danger`.
    pub const fn named(name: &'static str) -> Self {
        Self::Named(name)
    }

    /// The `data-tone` value, or `None` for no colour.
    pub(crate) fn value(self) -> Option<&'static str> {
        match self {
            Self::Neutral => None,
            Self::Info => Some("info"),
            Self::Success => Some("success"),
            Self::Warning => Some("warning"),
            Self::Danger => Some("danger"),
            Self::Named(name) => valid_name(name).then_some(name),
        }
    }
}

/// Whether `name` is safe as a tone: `[a-z][a-z0-9-]{0,31}`.
fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= 32
        && chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// One small fact under a title: an icon or a flag and some text, such as a
/// device or a place.
///
/// The start slot takes any node, so a flag from any set fits beside the text.
/// It is hidden from assistive technology: what it shows is in the text.
///
/// ```
/// use navree_ui::{Meta, icons};
///
/// let device = Meta::icon(icons::MONITOR, "Safari on macOS");
/// let place = Meta::flag("🇮🇳", "Mumbai");
/// # let _ = (device, place);
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Meta {
    start: Option<Node>,
    text: Node,
    ltr: bool,
    /// The value a copy button after the text copies, and the button's name.
    copy: Option<(String, String)>,
    /// The words after a lock: why the value is hidden.
    hidden: Option<String>,
    /// Where the item links to add the value it lacks.
    add: Option<Href>,
    /// The avatar before a person's name.
    person: Option<Node>,
    /// The attributes given with [`attr`](Self::attr), for the item's element.
    attrs: Vec<Attr>,
}

impl Meta {
    /// Some text.
    pub fn new(text: impl Into<Node>) -> Self {
        Self {
            start: None,
            text: text.into(),
            ltr: false,
            copy: None,
            hidden: None,
            add: None,
            person: None,
            attrs: Vec::new(),
        }
    }

    /// A link that adds the value a record lacks, drawn in the link colour with a plus before
    /// it: "+ Add email" where an email would stand. Put the icon of what it adds before it with
    /// [`start`](Self::start). Its styles come with the record parts' sheet.
    ///
    /// ```
    /// use navree_ui::{Meta, icon, icons, render};
    ///
    /// let email = Meta::add("Add email", "/leads/241/edit#email").start(icon(icons::MAIL));
    /// let html = render(&Meta::list([email]));
    /// assert!(html.contains(r#"<a data-slot="meta-add" href="/leads/241/edit#email">"#));
    /// ```
    pub fn add(label: impl Into<Node>, href: impl Into<Href>) -> Self {
        let mut meta = Self::new(label);
        meta.add = Some(href.into());
        meta
    }

    /// A person by name with their avatar before it: "Lead manager \[IQ\] Imran Qureshi". Put the
    /// key before the avatar with [`start`](Self::start), which for a person is read out with the
    /// name, not hidden as an icon is. The avatar is hidden from assistive technology: the name
    /// says who it is. Its styles come with the record parts' sheet.
    ///
    /// ```
    /// use navree_ui::{Avatar, Meta, Size, Tone, render};
    ///
    /// let manager = Meta::person(
    ///     Avatar::initials("Imran Qureshi").size(Size::Xs).tone(Tone::named("blue")),
    ///     "Imran Qureshi",
    /// )
    /// .start("Lead manager");
    /// let html = render(&Meta::list([manager]));
    /// assert!(html.contains(r#"<span data-slot="meta-key">Lead manager</span>"#));
    /// assert!(html.contains(r#"<span data-slot="meta-avatar" aria-hidden="true">"#));
    /// ```
    pub fn person(avatar: Avatar, name: impl Into<Node>) -> Self {
        let mut meta = Self::new(name);
        meta.person = Some(avatar.into());
        meta
    }

    /// Puts a small copy button after the text that copies `value`, named `label` ("Copy the
    /// phone number"): the copy the toolkit's [`CopyField`](crate::CopyField) does, which marks
    /// the button copied for a moment. It needs the core runtime, and shows only where scripts
    /// run. Its styles come with the record parts' sheet.
    ///
    /// ```
    /// use navree_ui::{Meta, icons, render};
    ///
    /// let phone = Meta::icon(icons::PHONE, "+919814483059")
    ///     .ltr()
    ///     .copy("+919814483059", "Copy the phone number");
    /// let html = render(&Meta::list([phone]));
    /// assert!(html.contains(r#"<button data-slot="meta-copy" type="button" aria-label="Copy the phone number" data-script-only"#));
    /// ```
    pub fn copy(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
        self.copy = Some((value.into(), label.into()));
        self
    }

    /// Puts a lock and `label` after the text, quieter: the value is hidden from this reader
    /// ("Hidden by your role"), and the text shows what they may see of it ("+91 ••••• 83059").
    /// Its styles come with the record parts' sheet.
    pub fn hidden(mut self, label: impl Into<String>) -> Self {
        self.hidden = Some(label.into());
        self
    }

    /// An icon, then some text.
    pub fn icon(glyph: Icon, text: impl Into<Node>) -> Self {
        Self::new(text).start(icon(glyph))
    }

    /// A flag (or any small picture), then some text.
    pub fn flag(flag: impl Into<Node>, text: impl Into<Node>) -> Self {
        Self::new(text).start(flag)
    }

    /// Puts any node before the text.
    pub fn start(mut self, start: impl Into<Node>) -> Self {
        self.start = Some(start.into());
        self
    }

    /// Reads the text left to right whatever the page's direction: an email
    /// address, an IP address.
    pub fn ltr(mut self) -> Self {
        self.ltr = true;
        self
    }

    /// Sets an attribute on the item's own element, the list item that holds the fact, and on
    /// nothing inside it: a mark an app measures the fact by. A fact drawn without one is
    /// drawn as it always was.
    ///
    /// ```
    /// use navree_ui::{Meta, render};
    ///
    /// let html = render(&Meta::list([Meta::new("Due today").attr("data-mark", "due")]));
    /// assert!(html.contains(r#"<li data-slot="meta-item" data-mark="due">"#));
    /// ```
    pub fn attr(mut self, name: &'static str, value: impl Into<AttrValue>) -> Self {
        self.attrs.extend(kept_attr(name, value));
        self
    }

    /// Facts in a row that wraps: under a card's title, beside a record's name.
    /// Nothing at all when there are none.
    ///
    /// ```
    /// use navree_ui::{Meta, icons, render};
    ///
    /// let facts = Meta::list([Meta::icon(icons::LIST_CHECKS, "2/3"), Meta::new("Due today")]);
    /// assert!(render(&facts).contains(r#"<ul data-slot="meta">"#));
    /// ```
    pub fn list(items: impl IntoIterator<Item = Meta>) -> Node {
        meta_list(items.into_iter().collect()).unwrap_or(Node::Empty)
    }

    pub(crate) fn into_item(self) -> Node {
        let person = self.person.is_some();
        let start = self.start.map(|start| {
            if person {
                el("span").slot("meta-key").child(start)
            } else {
                el("span")
                    .slot("meta-start")
                    .attr("aria-hidden", "true")
                    .child(start)
            }
        });
        let avatar = self.person.map(|avatar| {
            el("span")
                .slot("meta-avatar")
                .attr("aria-hidden", "true")
                .child(avatar)
        });
        let text = el("bdi").child(self.text);
        let text = match self.add {
            Some(href) => el("a")
                .slot("meta-add")
                .href(href)
                .children((icon(icons::PLUS), text)),
            None => el("span")
                .slot("meta-text")
                .attr_opt("dir", self.ltr.then_some("ltr"))
                .child(text),
        };
        let copy = self.copy.map(|(value, label)| {
            el("button")
                .slot("meta-copy")
                .attr("type", "button")
                .attr("aria-label", label)
                .flag("data-script-only", true)
                .on_click_one(Cmd::copy(value))
                .uses(Uses::CORE)
                .child(icon(icons::COPY))
        });
        let hidden = self.hidden.map(|label| {
            el("span")
                .slot("meta-hidden")
                .children((icon(icons::LOCK), label))
        });
        let record = person || copy.is_some() || hidden.is_some() || text.tag == "a";
        el("li")
            .slot("meta-item")
            .kept_attrs(self.attrs)
            .uses(if record {
                Uses::RECORD_PARTS
            } else {
                Uses::NONE
            })
            .children((start, avatar, text, copy, hidden))
            .into()
    }
}

/// A list of meta items, or nothing when there are none.
pub(crate) fn meta_list(items: Vec<Meta>) -> Option<Node> {
    if items.is_empty() {
        return None;
    }
    Some(
        el("ul")
            .slot("meta")
            .children(items.into_iter().map(Meta::into_item).collect::<Vec<_>>())
            .into(),
    )
}

/// The notice over a list that has rows left out: "3 items were hidden. Show them".
/// Ticking its box shows the rows with no script, and a dismiss button (shown when
/// the runtime is there) removes the notice. It is in the page even with nothing
/// left out, hidden, when `always` says the list is live: a live feed that brings a
/// filtered row can then say so, as the runtime writes the count into it from the
/// rows marked `filtered`. A list that isn't live has no notice when it has no rows
/// left out, so a page of them still ships no script.
pub(crate) fn hidden_notice(
    id: &str,
    count: usize,
    words: &DisplayLabels,
    always: bool,
) -> Option<Node> {
    if count == 0 && !always {
        return None;
    }
    let notice = format!("{id}-hidden");
    let text = format!("{id}-hidden-text");
    Some(
        el("div")
            .slot("hidden-notice")
            .id(notice.clone())
            .flag("hidden", count == 0)
            .children((
                el("p")
                    .slot("hidden-notice-text")
                    .id(text.clone())
                    .attr("data-ui-one", words.hidden_one.to_string())
                    .attr("data-ui-many", words.hidden_many.to_string())
                    .child(words.hidden(count)),
                el("label").slot("hidden-notice-toggle").children((
                    el("input")
                        .slot("reveal")
                        .attr("type", "checkbox")
                        .attr("aria-describedby", text),
                    el("span")
                        .attr("data-state", "off")
                        .child(words.show_hidden.to_string()),
                    el("span")
                        .attr("data-state", "on")
                        .child(words.hide_hidden.to_string()),
                )),
                el("button")
                    .slot("hidden-notice-dismiss")
                    .attr("type", "button")
                    .attr("aria-label", words.dismiss.to_string())
                    .on_click(vec![
                        Cmd::set_attr(notice.clone(), "data-dismissed", ""),
                        Cmd::hide(notice),
                    ])
                    .child(icon(icons::X)),
            ))
            .into(),
    )
}

/// A time zone: a name for the note and a fixed offset for the clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Zone {
    pub(crate) name: String,
    pub(crate) offset: i32,
}

/// The words the timeline, the feed and the outcome chips print. English by
/// default; pass your own for another language. `{n}`, `{zone}` and `{gap}` are
/// filled in.
#[derive(Clone, Debug)]
#[allow(missing_docs)]
pub struct DisplayLabels {
    pub hidden_one: Cow<'static, str>,
    pub hidden_many: Cow<'static, str>,
    pub show_hidden: Cow<'static, str>,
    pub hide_hidden: Cow<'static, str>,
    pub dismiss: Cow<'static, str>,
    pub connecting: Cow<'static, str>,
    pub live: Cow<'static, str>,
    pub reconnecting: Cow<'static, str>,
    pub paused: Cow<'static, str>,
    pub closed: Cow<'static, str>,
    pub times_in: Cow<'static, str>,
    pub timeline_empty: Cow<'static, str>,
    pub feed_empty: Cow<'static, str>,
    pub failed: Cow<'static, str>,
    pub retry: Cow<'static, str>,
    pub apply: Cow<'static, str>,
    pub loading: Cow<'static, str>,
    pub upcoming: Cow<'static, str>,
    pub gap_under_a_second: Cow<'static, str>,
    pub gap_after: Cow<'static, str>,
    pub second: Cow<'static, str>,
    pub minute: Cow<'static, str>,
    pub hour: Cow<'static, str>,
    pub day: Cow<'static, str>,
    pub outcome_yes: Cow<'static, str>,
    pub outcome_no: Cow<'static, str>,
    pub new_one: Cow<'static, str>,
    pub new_many: Cow<'static, str>,
}

impl Default for DisplayLabels {
    fn default() -> Self {
        Self {
            hidden_one: "1 item was hidden.".into(),
            hidden_many: "{n} items were hidden.".into(),
            show_hidden: "Show them".into(),
            hide_hidden: "Hide them".into(),
            dismiss: "Dismiss".into(),
            connecting: "Connecting".into(),
            live: "Live".into(),
            reconnecting: "Reconnecting".into(),
            paused: "Paused".into(),
            closed: "Not live".into(),
            times_in: "Times in {zone}".into(),
            timeline_empty: "No events yet".into(),
            feed_empty: "Nothing yet".into(),
            failed: "This couldn't load.".into(),
            retry: "Try again".into(),
            apply: "Apply".into(),
            loading: "Loading".into(),
            upcoming: "Upcoming".into(),
            gap_under_a_second: "under 1 s".into(),
            gap_after: "{gap} after the previous step".into(),
            second: "s".into(),
            minute: "min".into(),
            hour: "h".into(),
            day: "d".into(),
            outcome_yes: "yes".into(),
            outcome_no: "no".into(),
            new_one: "1 new item".into(),
            new_many: "{n} new items".into(),
        }
    }
}

impl DisplayLabels {
    /// The hidden-items sentence for `count`.
    pub(crate) fn hidden(&self, count: usize) -> String {
        if count == 1 {
            self.hidden_one.to_string()
        } else {
            self.hidden_many.replace("{n}", &count.to_string())
        }
    }

    /// `+1 min`, `+2 h 5 min`, `under 1 s`: the time between two events.
    pub(crate) fn gap(&self, seconds: u64) -> String {
        if seconds == 0 {
            return self.gap_under_a_second.to_string();
        }
        let unit = |amount: u64, name: &str| format!("{amount} {name}");
        let two = |big: (u64, &str), small: (u64, &str)| {
            if small.0 == 0 {
                format!("+{}", unit(big.0, big.1))
            } else {
                format!("+{} {}", unit(big.0, big.1), unit(small.0, small.1))
            }
        };
        match seconds {
            1..=59 => format!("+{}", unit(seconds, &self.second)),
            60..=3599 => two((seconds / 60, &self.minute), (seconds % 60, &self.second)),
            3600..=86_399 => two(
                (seconds / 3600, &self.hour),
                (seconds % 3600 / 60, &self.minute),
            ),
            _ => two(
                (seconds / 86_400, &self.day),
                (seconds % 86_400 / 3600, &self.hour),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_read_in_the_two_largest_units() {
        let words = DisplayLabels::default();
        assert_eq!(words.gap(0), "under 1 s");
        assert_eq!(words.gap(1), "+1 s");
        assert_eq!(words.gap(59), "+59 s");
        assert_eq!(words.gap(60), "+1 min");
        assert_eq!(words.gap(90), "+1 min 30 s");
        assert_eq!(words.gap(3599), "+59 min 59 s");
        assert_eq!(words.gap(3600), "+1 h");
        assert_eq!(words.gap(7500), "+2 h 5 min");
        assert_eq!(words.gap(86_400), "+1 d");
        assert_eq!(words.gap(90_000), "+1 d 1 h");
        assert!(words.gap(u64::MAX).starts_with('+'));
    }

    #[test]
    fn a_tone_name_is_checked() {
        assert_eq!(Tone::named("brand").value(), Some("brand"));
        assert_eq!(Tone::named("brand-2").value(), Some("brand-2"));
        for bad in [
            "",
            "Brand",
            "x;y",
            "9lives",
            "a b",
            "a\"b",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ] {
            assert_eq!(Tone::Named(bad).value(), None, "{bad:?}");
        }
        assert_eq!(Tone::Neutral.value(), None);
        assert_eq!(Tone::Danger.value(), Some("danger"));
    }
}
