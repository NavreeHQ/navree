//! Composer: the frame of an activity composer, a row of kinds to add (a note, a call log, a
//! follow-up) over the open kind's form, and the foot that form draws in it.

use super::actions::{Button, ButtonVariant, Toggle};
use super::{Size, icon, root_methods};
use crate::html::Href;
use crate::icons::{self, Icon};
use crate::node::{Element, Node, Uses, el, into_node};

/// One kind in a [`Composer`]'s row: a link to the composer with that kind's form open, with
/// its icon and label. The current kind is underlined; a locked one shows a lock after its
/// label and links nowhere.
///
/// ```
/// use navree_ui::{ComposerKind, icons, render};
///
/// let note = render(&ComposerKind::new("Note", icons::NOTEBOOK_PEN, "?add=note").current(true).into());
/// assert!(note.starts_with(r#"<a data-slot="composer-kind" href="?add=note" aria-current="true">"#));
/// let locked = render(&ComposerKind::new("Email", icons::MAIL, "?add=email").locked(true).into());
/// assert!(locked.starts_with(r#"<a data-slot="composer-kind" role="link" aria-disabled="true">"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct ComposerKind {
    label: Node,
    icon: Icon,
    href: Href,
    current: bool,
    locked: bool,
}

impl ComposerKind {
    /// A kind reading `label` after `icon`, linking to `href`.
    pub fn new(label: impl Into<Node>, icon: Icon, href: impl Into<Href>) -> Self {
        Self {
            label: label.into(),
            icon,
            href: href.into(),
            current: false,
            locked: false,
        }
    }

    /// Marks it the open kind (`aria-current="true"`). `false` writes nothing.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Locks it: a lock after the label, and no link. `false` writes nothing.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    fn into_node(self) -> Node {
        let root = el("a").slot("composer-kind");
        if self.locked {
            return root
                .attr("role", "link")
                .attr("aria-disabled", "true")
                .children((
                    icon(self.icon),
                    self.label,
                    el("span")
                        .slot("composer-kind-lock")
                        .child(icon(icons::LOCK)),
                ))
                .into();
        }
        root.href(self.href)
            .attr_opt("aria-current", self.current.then_some("true"))
            .children((icon(self.icon), self.label))
            .into()
    }
}

/// The frame of an activity composer: a row of kinds to add, something at the row's end such
/// as a "Templates" button, and under it the open kind's form, drawn borderless inside the
/// frame. A [`FormView`](crate::form::FormView) given a [`ComposerFoot`] draws in the
/// composer's look.
///
/// ```
/// use navree_ui::{Button, ButtonVariant, Composer, ComposerKind, Size, icons, render};
///
/// let composer = Composer::new("Add to the activity")
///     .kind(ComposerKind::new("Note", icons::NOTEBOOK_PEN, "?add=note").current(true))
///     .kind(ComposerKind::new("Call log", icons::PHONE, "?add=call"))
///     .end(Button::ghost("Templates").size(Size::Xs).icon(icons::FILE_TEXT));
/// let html = render(&composer.into());
/// assert!(html.starts_with(r#"<section data-slot="composer" aria-label="Add to the activity">"#));
/// assert!(html.contains(r#"<span data-slot="composer-kinds-end">"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Composer {
    el: Element,
    kinds: Vec<ComposerKind>,
    end: Option<Node>,
    form: Option<Node>,
}

impl Composer {
    /// An empty composer, labelled `label` for assistive technology.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            el: el("section")
                .slot("composer")
                .attr("aria-label", label.into())
                .uses(Uses::ACTIVITY),
            kinds: Vec::new(),
            end: None,
            form: None,
        }
    }

    /// Adds a kind to the row.
    pub fn kind(mut self, kind: ComposerKind) -> Self {
        self.kinds.push(kind);
        self
    }

    /// Puts `node` at the end of the kinds' row: a "Templates" button.
    pub fn end(mut self, node: impl Into<Node>) -> Self {
        self.end = Some(node.into());
        self
    }

    /// The open kind's form, drawn borderless inside the frame: a
    /// [`FormView`](crate::form::FormView) with [`composer`](crate::form::FormView::composer).
    pub fn form(mut self, form: impl Into<Node>) -> Self {
        self.form = Some(form.into());
        self
    }

    fn into_node(self) -> Node {
        let kinds = el("div").slot("composer-kinds").children((
            self.kinds,
            self.end
                .map(|end| el("span").slot("composer-kinds-end").child(end)),
        ));
        self.el.children((kinds, self.form)).into()
    }
}

/// The foot of a form drawn as a composer's, given to
/// [`FormView::composer`](crate::form::FormView::composer): small buttons to attach a file
/// and to mention a colleague, a switch of the form drawn as a "Pin" toggle button, a keyboard
/// hint, then the submit button at the end. The form's text boxes come first, borderless, and
/// its other fields in a compact row between them and the foot.
///
/// ```
/// use navree_ui::ComposerFoot;
///
/// let foot = ComposerFoot::new()
///     .attach("Attach a file", "?add=note&attach=1")
///     .mention("Mention a colleague")
///     .pin("pinned", "Pin")
///     .hint(vec!["Ctrl", "Enter"], "to save");
/// # let _ = foot;
/// ```
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct ComposerFoot {
    attach: Option<(String, Href)>,
    mention: Option<String>,
    pin: Option<(&'static str, Node)>,
    hint: Option<(Vec<String>, Node)>,
}

impl ComposerFoot {
    /// A foot with only the submit button.
    pub fn new() -> Self {
        Self::default()
    }

    /// A paperclip button, named `label`, linking to `href`, where a file is attached.
    pub fn attach(mut self, label: impl Into<String>, href: impl Into<Href>) -> Self {
        self.attach = Some((label.into(), href.into()));
        self
    }

    /// A button, named `label`, that puts an `@` at the caret in the form's text: the runtime's
    /// activity module does it, and with no script the button is not drawn.
    pub fn mention(mut self, label: impl Into<String>) -> Self {
        self.mention = Some(label.into());
        self
    }

    /// Draws the form's switch `field` as a ghost toggle button with a pin and `label`, in the
    /// foot, in place of its own row. It posts as the switch does.
    pub fn pin(mut self, field: &'static str, label: impl Into<Node>) -> Self {
        self.pin = Some((field, label.into()));
        self
    }

    /// Keys and a word on what they do, "Ctrl + Enter to save", before the submit button. The
    /// runtime's activity module submits the form on Ctrl+Enter or Cmd+Enter; the hint shows
    /// only where it does, and not on a phone.
    pub fn hint(mut self, keys: Vec<&str>, text: impl Into<Node>) -> Self {
        self.hint = Some((keys.into_iter().map(str::to_owned).collect(), text.into()));
        self
    }

    /// The field the foot draws as its pin toggle, if any.
    pub(crate) fn pin_field(&self) -> Option<&'static str> {
        self.pin.as_ref().map(|(field, _)| *field)
    }

    /// The foot, with the pin toggle on when `pin_on` and `submit` at the end.
    pub(crate) fn draw(self, pin_on: bool, submit: Option<Button>) -> Element {
        let attach = self.attach.map(|(label, href)| {
            Button::icon_only(icons::PAPERCLIP, label)
                .variant(ButtonVariant::Ghost)
                .size(Size::Xs)
                .href(href)
        });
        let mention = self.mention.map(|label| {
            el("span").flag("data-script-only", true).child(
                Button::icon_only(icons::USERS, label)
                    .variant(ButtonVariant::Ghost)
                    .size(Size::Xs)
                    .attr("data-composer-mention", ""),
            )
        });
        let pin = self.pin.map(|(field, label)| {
            Toggle::new(field, label)
                .pressed(pin_on)
                .icon(icons::PIN)
                .size(Size::Xs)
                .attr("data-composer-pin", "")
        });
        let hint = self.hint.map(|(keys, text)| {
            let mut parts: Vec<Node> = Vec::with_capacity(keys.len() * 2 + 1);
            for (at, key) in keys.into_iter().enumerate() {
                if at > 0 {
                    parts.push(
                        el("span")
                            .slot("composer-hint-sep")
                            .attr("aria-hidden", "true")
                            .child("+")
                            .into(),
                    );
                }
                parts.push(el("kbd").slot("kbd").child(key).into());
            }
            parts.push(el("span").slot("composer-hint-text").child(text).into());
            el("span").flag("data-script-only", true).child(
                el("span")
                    .slot("composer-hint")
                    .attr("data-hint", "keyboard")
                    .child(parts),
            )
        });
        // The space between the tools and the hint and submit button, which keeps the button at
        // the end whether the hint shows or not (it hides on a phone and with no script).
        let space = el("span").slot("composer-foot-space");
        el("div")
            .slot("composer-foot")
            .children((attach, mention, pin, space, hint, submit))
    }
}

/// A composer form's fields: its text boxes first, then its other fields in a compact row.
pub(crate) fn composer_fields(text: Vec<Element>, row: Vec<Element>) -> Node {
    Node::list((
        (!text.is_empty()).then(|| el("div").slot("composer-text").child(text)),
        (!row.is_empty()).then(|| el("div").slot("composer-row").child(row)),
    ))
}

root_methods!(Composer);
into_node!(ComposerKind, Composer);
