//! Presence and RecordPager: what a record page's top bar shows at its end, who else is
//! looking at the record and where it stands in the list it was opened from.

use std::borrow::Cow;

use super::{Avatar, Button, ButtonVariant, Kbd, Size, root_methods};
use crate::html::Href;
use crate::icons;
use crate::node::{AttrValue, Element, Node, Uses, el, into_node};

/// Who else has the record open: their avatar, often with its
/// [online dot](crate::Avatar::online), and a few words ("Tanvi Arora is viewing"). Give it to
/// [`AppPage::presence`](crate::AppPage::presence) to draw it at the end of the top bar.
///
/// ```
/// use navree_ui::{Avatar, Presence, Size, render};
///
/// let viewing = Presence::new(
///     Avatar::initials("Tanvi Arora").size(Size::Xs).online(),
///     "Tanvi Arora is viewing",
/// );
/// let html = render(&viewing.into());
/// assert!(html.starts_with(r#"<span data-slot="presence">"#));
/// assert!(html.ends_with("Tanvi Arora is viewing</span>"));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Presence {
    el: Element,
    avatar: Avatar,
    text: Node,
}

impl Presence {
    /// `avatar`, then `text`.
    pub fn new(avatar: Avatar, text: impl Into<Node>) -> Self {
        Self {
            el: el("span").slot("presence").uses(Uses::RECORD_PARTS),
            avatar,
            text: text.into(),
        }
    }

    fn into_node(self) -> Node {
        self.el.children((self.avatar, self.text)).into()
    }
}

/// Where the record stands in the list it was opened from, and the way to the one before and
/// the one after: "5 of 248 in All leads", the keys that move, and two buttons. Each key is a
/// [hotkey](crate::Element::hotkey) on its link: pressed while the focus is not in a field, it
/// follows the link, with the keys module (about a kilobyte), so moving needs no script of the
/// page's own. Give it to [`AppPage::pager`](crate::AppPage::pager) to draw it at the end of the
/// top bar. A way that is not given (the first record has none before it) draws no button and
/// no key.
///
/// ```
/// use navree_ui::{RecordPager, render};
///
/// let pager = RecordPager::new("5 of 248 in All leads")
///     .prev("/leads/240", "Previous lead", "k")
///     .next("/leads/242", "Next lead", "j");
/// let html = render(&pager.into());
/// assert!(html.contains(r#"<kbd data-slot="kbd">K</kbd>"#));
/// assert!(html.contains(r#"data-ui-hotkey="j" aria-keyshortcuts="j""#));
/// assert!(html.contains(r#"href="/leads/242""#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct RecordPager {
    el: Element,
    /// The element that holds the position and the keys.
    position_el: Element,
    position: Node,
    prev: Option<Way>,
    next: Option<Way>,
}

/// One way out of the record: where it leads, what it is called and its key.
#[derive(Clone, Debug)]
struct Way {
    href: Href,
    label: Cow<'static, str>,
    key: &'static str,
}

impl RecordPager {
    /// A pager saying where the record stands: `position`.
    pub fn new(position: impl Into<Node>) -> Self {
        Self {
            el: el("div").slot("record-pager").uses(Uses::RECORD_PARTS),
            position_el: el("span").slot("record-pager-position"),
            position: position.into(),
            prev: None,
            next: None,
        }
    }

    /// The way to the record before: a link to `href` named `label` ("Previous lead"), drawn as
    /// an arrow up, that `key` follows ("k").
    pub fn prev(
        mut self,
        href: impl Into<Href>,
        label: impl Into<Cow<'static, str>>,
        key: &'static str,
    ) -> Self {
        self.prev = Some(Way {
            href: href.into(),
            label: label.into(),
            key,
        });
        self
    }

    /// The way to the record after: a link to `href` named `label` ("Next lead"), drawn as an
    /// arrow down, that `key` follows ("j").
    pub fn next(
        mut self,
        href: impl Into<Href>,
        label: impl Into<Cow<'static, str>>,
        key: &'static str,
    ) -> Self {
        self.next = Some(Way {
            href: href.into(),
            label: label.into(),
            key,
        });
        self
    }

    /// Sets an attribute on the element that holds the position and its keys ("5 of 248 in All
    /// leads"), and on nothing else: a mark an app measures the position by. The pager's own
    /// [`attr`](Self::attr) marks the whole pager, its buttons with it. A pager drawn without
    /// one is drawn as it always was.
    ///
    /// ```
    /// use navree_ui::{RecordPager, render};
    ///
    /// let pager = RecordPager::new("5 of 248").position_attr("data-mark", "pager.position");
    /// let html = render(&pager.into());
    /// assert!(html.contains(r#"<span data-slot="record-pager-position" data-mark="pager.position">"#));
    /// ```
    pub fn position_attr(mut self, name: &'static str, value: impl Into<AttrValue>) -> Self {
        self.position_el = self.position_el.attr(name, value);
        self
    }

    fn into_node(self) -> Node {
        let keys: Vec<Node> = [&self.prev, &self.next]
            .into_iter()
            .flatten()
            .map(|way| Kbd::new(way.key.to_uppercase()).into())
            .collect();
        let button = |way: Way, glyph| {
            Button::icon_only(glyph, way.label.into_owned())
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .href(way.href)
                .hotkey(way.key)
        };
        self.el
            .children((
                self.position_el.children((
                    self.position,
                    (!keys.is_empty()).then(|| {
                        el("span")
                            .slot("record-pager-keys")
                            .attr("aria-hidden", "true")
                            .child(keys)
                    }),
                )),
                self.prev.map(|way| button(way, icons::CHEVRON_UP)),
                self.next.map(|way| button(way, icons::CHEVRON_DOWN)),
            ))
            .into()
    }
}

root_methods!(Presence, RecordPager);
into_node!(Presence, RecordPager);
