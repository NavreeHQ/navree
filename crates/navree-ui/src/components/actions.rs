//! Button, ButtonGroup, Toggle, ToggleButton.

use super::{Size, icon, root_methods};
use crate::cmd::Commands;
use crate::html::Href;
use crate::icons::Icon;
use crate::node::{Element, IntoNodes, Node, Uses, el, into_node};
use crate::render::POST_FORM;

/// How a button looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonVariant {
    /// The one main action: green.
    Primary,
    /// A filled, quiet action: the default.
    #[default]
    Secondary,
    /// A line around it.
    Outline,
    /// No fill until hovered.
    Ghost,
    /// Something that destroys.
    Destructive,
    /// Looks like a link.
    Link,
    /// Something that destroys, quieter than [`Destructive`](Self::Destructive): the danger
    /// colour on no fill, with a faint line of it around, and a thin tint of it on hover. It
    /// links the looks stylesheet.
    DestructiveOutline,
}

/// What a `<button>` does in a form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonKind {
    /// Nothing by itself: the default.
    #[default]
    Button,
    /// Submits the form.
    Submit,
    /// Resets the form.
    Reset,
}

/// A button, or a link that looks like one when it has an [`href`](Self::href).
///
/// ```
/// use navree_ui::{Button, icons, render};
///
/// let html = render(&Button::primary("Edit").href("/deals/1/edit").into());
/// assert_eq!(html, r#"<a data-slot="button" data-variant="primary" href="/deals/1/edit">Edit</a>"#);
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Button {
    label: Option<Node>,
    aria_label: Option<Node>,
    variant: ButtonVariant,
    size: Size,
    start: Option<Icon>,
    end: Option<Icon>,
    href: Option<Href>,
    post: Option<Href>,
    kind: ButtonKind,
    disabled: bool,
    block: bool,
    inline: bool,
    pending: bool,
    loading_text: Option<String>,
    el: Element,
}

impl Button {
    /// A button with the default look.
    pub fn new(label: impl Into<Node>) -> Self {
        Self {
            label: Some(label.into()),
            aria_label: None,
            variant: ButtonVariant::Secondary,
            size: Size::Md,
            start: None,
            end: None,
            href: None,
            post: None,
            kind: ButtonKind::Button,
            disabled: false,
            block: false,
            inline: false,
            pending: false,
            loading_text: None,
            el: el("button"),
        }
    }

    /// The one main action.
    pub fn primary(label: impl Into<Node>) -> Self {
        Self::new(label).variant(ButtonVariant::Primary)
    }

    /// A button with a line around it.
    pub fn outline(label: impl Into<Node>) -> Self {
        Self::new(label).variant(ButtonVariant::Outline)
    }

    /// A button with no fill until hovered.
    pub fn ghost(label: impl Into<Node>) -> Self {
        Self::new(label).variant(ButtonVariant::Ghost)
    }

    /// A button that destroys something.
    pub fn destructive(label: impl Into<Node>) -> Self {
        Self::new(label).variant(ButtonVariant::Destructive)
    }

    /// A button with an icon and no text. It must say what it does, so the
    /// accessible label is required.
    pub fn icon_only(glyph: Icon, label: impl Into<String>) -> Self {
        let mut button = Self::new(Node::Empty);
        button.label = None;
        button.start = Some(glyph);
        button.aria_label = Some(Node::Text(label.into().into()));
        button.el = button.el.flag("data-icon-only", true);
        button
    }

    /// Sets the look.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Adds an icon before the label.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.start = Some(glyph);
        self
    }

    /// Adds an icon after the label.
    pub fn icon_end(mut self, glyph: Icon) -> Self {
        self.end = Some(glyph);
        self
    }

    /// Makes this a link.
    pub fn href(mut self, href: impl Into<Href>) -> Self {
        self.href = Some(href.into());
        self.post = None;
        self
    }

    /// Makes this post to `action` when pressed, in place of linking: "Record walk-in", "Mark
    /// done" or "Send receipt", an action that changes something. It is a submit button tied
    /// to the page's one hidden post form (`form="ui-post"`), so it needs no form around it
    /// and keeps its look, size and icons. A link it had is dropped. A
    /// [disabled](Self::disabled) button names no post form, so it posts nothing.
    ///
    /// ```
    /// use navree_ui::{Button, icons, render};
    ///
    /// let walk_in = Button::new("Record walk-in").icon(icons::PLUS).post("/leads/241/walk-ins");
    /// let html = render(&walk_in.into());
    /// assert!(html.contains(r#"type="submit" form="ui-post" formaction="/leads/241/walk-ins" formmethod="post""#));
    /// ```
    pub fn post(mut self, action: impl Into<Href>) -> Self {
        self.post = Some(action.into());
        self.href = None;
        self
    }

    /// Says this link is the page being shown: `aria-current="page"`, which a screen reader
    /// reads out. The button is drawn raised, as the chosen item of a
    /// [segmented](ButtonGroup::segmented) group is. `false` writes nothing.
    ///
    /// ```
    /// use navree_ui::{Button, render};
    ///
    /// let mine = Button::new("Mine").href("/deals/mine").current(true);
    /// assert!(render(&mine.into()).contains(r#"aria-current="page""#));
    /// let team = Button::new("Team").href("/deals/team").current(false);
    /// assert!(!render(&team.into()).contains("aria-current"));
    /// ```
    pub fn current(mut self, current: bool) -> Self {
        if current {
            self.el = self.el.attr("aria-current", "page");
        }
        self
    }

    /// Says this link may be fetched ahead of a click (see
    /// [`Element::prefetch`](crate::Element::prefetch)). Only for a link whose `GET`
    /// changes nothing.
    pub fn prefetch(mut self) -> Self {
        self.el = self.el.prefetch();
        self
    }

    /// Says this link is fetched as soon as the page is quiet (see
    /// [`Element::prefetch_eager`](crate::Element::prefetch_eager)).
    pub fn prefetch_eager(mut self) -> Self {
        self.el = self.el.prefetch_eager();
        self
    }

    /// Makes this submit its form.
    ///
    /// In a list that is sorted, filtered or redrawn, give each row its own small form
    /// around its button, or use a plain button with a command. Never tie a submit
    /// button in every row to one form with `form=`, or wrap the rows in a form: in
    /// Chromium, each such button that moves makes the form recount its controls across
    /// the whole page, so a thousand rows cost a phone most of a second on every sort.
    pub fn submit(mut self) -> Self {
        self.kind = ButtonKind::Submit;
        self
    }

    /// Associates this button with the `<form>` whose `id` is `form_id`, so a submit button in a
    /// sheet or dialog footer submits a form inside its body.
    pub fn form(mut self, form_id: impl Into<String>) -> Self {
        self.el = self.el.attr("form", form_id.into());
        self
    }

    /// The button as a form's submit button: it submits, and a link it had is dropped.
    pub(crate) fn into_submit(mut self) -> Self {
        self.href = None;
        self.kind = ButtonKind::Submit;
        self
    }

    /// Sets what it does in a form.
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Disables it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fills the width.
    pub fn block(mut self) -> Self {
        self.block = true;
        self
    }

    /// Draws a [`ButtonVariant::Link`] button inline: no control box (`height: auto`,
    /// `padding: 0`), aligned to the start of its container, and set in the theme's
    /// `inline_link` text step. On other variants it writes nothing. It links the looks
    /// stylesheet.
    ///
    /// ```
    /// use navree_ui::{Button, ButtonVariant, render};
    ///
    /// let link = Button::new("Acme Logistics")
    ///     .variant(ButtonVariant::Link)
    ///     .href("/orgs/acme")
    ///     .inline();
    /// assert_eq!(
    ///     render(&link.into()),
    ///     r#"<a data-slot="button" data-variant="link" data-inline href="/orgs/acme">Acme Logistics</a>"#
    /// );
    /// ```
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Shows the pending state from the first render.
    pub fn pending(mut self, pending: bool) -> Self {
        self.pending = pending;
        self
    }

    /// The words the button says while it is pending, beside its spinner: `Saving…` for
    /// `Save`. Without them, a pending button shows the spinner alone over its hidden label.
    /// The button is as wide as the wider of its label and these words, so it doesn't move
    /// when it starts or stops, and its name for assistive technology is the words it shows.
    /// It is pending from the first render with [`pending`](Self::pending), and while the
    /// form it submits is on its way.
    ///
    /// ```
    /// use navree_ui::{Button, render};
    ///
    /// let html = render(&Button::primary("Save").submit().loading_text("Saving…").into());
    /// assert!(html.contains(r#"<span data-slot="button-label">Save</span><span data-slot="button-loading">Saving…</span>"#));
    /// ```
    pub fn loading_text(mut self, text: impl Into<String>) -> Self {
        self.loading_text = Some(text.into());
        self
    }

    /// Opens the `<dialog>` with this id, natively, with no script.
    pub fn opens_dialog(mut self, dialog: impl Into<String>) -> Self {
        self.el = self
            .el
            .attr("command", "show-modal")
            .attr("commandfor", dialog.into());
        self
    }

    /// Closes the `<dialog>` with this id, natively, with no script.
    pub fn closes_dialog(mut self, dialog: impl Into<String>) -> Self {
        self.el = self
            .el
            .attr("command", "close")
            .attr("commandfor", dialog.into());
        self
    }

    /// Runs commands in the browser when clicked.
    pub fn on_click(mut self, commands: impl Into<Commands>) -> Self {
        self.el = self.el.on_click(commands);
        self
    }

    /// Says a page with this button loads `uses`.
    pub(crate) fn with_uses(mut self, uses: crate::node::Uses) -> Self {
        self.el = self.el.uses(uses);
        self
    }

    /// Sets `form`, `name` and the like, on the button itself.
    pub fn named(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.el = self
            .el
            .attr("name", name.into())
            .attr("value", value.into());
        self
    }

    /// Says what the button is for, when its look does not: a native client
    /// places it as its own system places that kind of action. A browser's
    /// page does not change.
    #[cfg_attr(not(feature = "native-preview"), allow(unused_variables, unused_mut))]
    pub fn role(mut self, role: crate::Role) -> Self {
        #[cfg(feature = "native-preview")]
        if crate::native::scope::native().is_some() {
            self.el = self.el.child(crate::hint::mark(role));
        }
        self
    }

    /// Says how the screen this button leads to is presented by a native client
    /// when the page knows (a form to fill in is a task, a record to glance at is
    /// a sheet); the shell's routes decide otherwise. A browser's page does not
    /// change.
    pub fn presented(mut self, how: crate::Presented) -> Self {
        self.el = self.el.presented(how);
        self
    }

    /// Says what the button does can be undone: a native client that asks nothing
    /// first for what can be undone (its system's guidelines say so) does not ask, and
    /// offers to undo it after. Say it of a destructive action that has an undo (an
    /// archive that a toast restores); without it, a destructive action that asks first
    /// is asked first. A browser's page does not change.
    ///
    /// ```
    /// use navree_ui::{Button, render};
    ///
    /// let archive = Button::destructive("Archive").undoable();
    /// assert!(render(&archive.into()).starts_with("<button "));
    /// ```
    #[cfg_attr(not(feature = "native-preview"), allow(unused_mut))]
    pub fn undoable(mut self) -> Self {
        #[cfg(feature = "native-preview")]
        self.el.say(|hints| hints.undoable = true);
        self
    }

    /// Says which standard action the button is, by its meaning: a native client draws
    /// its system's own symbol and label for it, whatever icon and words the page gave
    /// (the page's words still stand for a browser and for assistive technology). A
    /// browser's page does not change.
    ///
    /// ```
    /// use navree_ui::{Button, Standard, render};
    ///
    /// let share = Button::outline("Send the invoice").standard(Standard::Share);
    /// assert!(render(&share.into()).starts_with("<button "));
    /// ```
    #[cfg_attr(not(feature = "native-preview"), allow(unused_variables, unused_mut))]
    pub fn standard(mut self, standard: crate::Standard) -> Self {
        #[cfg(feature = "native-preview")]
        self.el.say(|hints| hints.standard = Some(standard));
        self
    }

    /// Says why a disabled button is disabled, in the page's words: a native client puts
    /// it where its system explains a control that does not respond (a hint, a tip on a
    /// long press, the description read aloud). A browser's page does not change; say
    /// it there too, in a `title` or beside the button, if it should be seen.
    ///
    /// ```
    /// use navree_ui::{Button, render};
    ///
    /// let resend = Button::new("Resend")
    ///     .disabled(true)
    ///     .reason("It went out at 09:41. It can go again after 09:46.");
    /// assert!(!render(&resend.into()).contains("09:41"));
    /// ```
    #[cfg_attr(not(feature = "native-preview"), allow(unused_variables, unused_mut))]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        #[cfg(feature = "native-preview")]
        self.el.say(|hints| hints.reason = Some(reason.into()));
        self
    }

    /// Says what a tap on the button starts on the device of a native app, in place of
    /// what it does in a browser: see [`Element::native_call`](crate::Element::native_call).
    /// The call is written only for a native client whose app says it has the call's
    /// feature. A browser's page does not change.
    ///
    /// ```
    /// use navree_ui::{Button, NativeCall, NativeProvider, render};
    ///
    /// let apple = Button::outline("Sign in with Apple").native_call(NativeCall::provider_sign_in(
    ///     NativeProvider::Apple,
    ///     "/api/auth/social/apple/native/nonce",
    ///     "/api/auth/social/apple/native/session",
    /// ));
    /// assert!(render(&apple.into()).starts_with("<button "));
    /// ```
    pub fn native_call(mut self, call: crate::NativeCall) -> Self {
        self.el = self.el.native_call(call);
        self
    }

    fn into_node(self) -> Node {
        let mut root = self.el;
        root.tag = if self.href.is_some() { "a" } else { "button" };
        let mut attrs = Vec::with_capacity(root.attrs.len() + 4);
        attrs.push(slot_attr());
        attrs.append(&mut root.attrs);
        root.attrs = attrs;
        root = match self.variant {
            ButtonVariant::Secondary => root,
            ButtonVariant::Primary => root.attr("data-variant", "primary"),
            ButtonVariant::Outline => root.attr("data-variant", "outline"),
            ButtonVariant::Ghost => root.attr("data-variant", "ghost"),
            ButtonVariant::Destructive => root.attr("data-variant", "destructive"),
            ButtonVariant::Link => root.attr("data-variant", "link"),
            ButtonVariant::DestructiveOutline => root
                .attr("data-variant", "destructive-outline")
                .uses(Uses::LOOKS),
        };
        let inline = self.inline && self.variant == ButtonVariant::Link;
        root = root
            .attr_opt("data-size", self.size.as_str())
            .flag("data-block", self.block)
            .flag("data-inline", inline)
            .flag("data-pending", self.pending);
        if inline {
            root = root.uses(Uses::LOOKS);
        }
        if let Some(Node::Text(label)) = &self.aria_label {
            root = root.attr("aria-label", label.clone());
        }
        root = match self.href {
            Some(href) => {
                let root = root.href(href);
                if self.disabled {
                    root.attr("aria-disabled", "true").attr("tabindex", -1_i64)
                } else {
                    root
                }
            }
            None => {
                let kind = match (self.kind, &self.post) {
                    (_, Some(_)) | (ButtonKind::Submit, None) => "submit",
                    (ButtonKind::Button, None) => "button",
                    (ButtonKind::Reset, None) => "reset",
                };
                let root = root.attr("type", kind).flag("disabled", self.disabled);
                match self.post {
                    Some(action) if !self.disabled => root
                        .attr("form", POST_FORM)
                        .attr("formaction", action)
                        .attr("formmethod", "post"),
                    _ => root,
                }
            }
        };
        let content = (self.start.map(icon), self.label, self.end.map(icon));
        let root = match self.loading_text {
            // The label and the words for the pending state take turns in one place.
            Some(words) => root.children((
                el("span").slot("button-label").children(content),
                el("span").slot("button-loading").child(words),
            )),
            None => root.children(content),
        };
        root.into()
    }
}

fn slot_attr() -> crate::node::Attr {
    crate::node::Attr {
        name: "data-slot",
        value: crate::node::AttrValue::Static("button"),
    }
}

/// Buttons joined together. It needs a label, because a group is a landmark
/// for assistive technology.
#[derive(Clone, Debug)]
#[must_use]
pub struct ButtonGroup {
    el: Element,
}

impl ButtonGroup {
    /// A group labelled `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            el: el("div")
                .slot("button-group")
                .attr("role", "group")
                .attr("aria-label", label.into()),
        }
    }

    /// Stacks the buttons.
    pub fn vertical(mut self) -> Self {
        self.el = self.el.attr("data-orientation", "vertical");
        self
    }

    /// Draws the group as a segmented control: a track in the theme's segment colour, its
    /// buttons on it, and the [current](Button::current) one raised in the chosen segment's
    /// colour, as [segmented tabs](crate::TabsVariant::Segmented) are drawn. Its items are
    /// often links, one to each place: each stays a link, with a link's keys, and the page
    /// needs no script. It links the looks stylesheet.
    ///
    /// ```
    /// use navree_ui::{Button, ButtonGroup, render};
    ///
    /// let mode = ButtonGroup::new("Mode").segmented().block().children((
    ///     Button::new("Mine").href("/deals/mine").current(true),
    ///     Button::new("Team").href("/deals/team"),
    /// ));
    /// let html = render(&mode.into());
    /// assert!(html.contains(r#"data-variant="segmented""#));
    /// assert!(html.contains(r#"<a data-slot="button" aria-current="page" href="/deals/mine">"#));
    /// ```
    pub fn segmented(mut self) -> Self {
        self.el = self.el.attr("data-variant", "segmented").uses(Uses::LOOKS);
        self
    }

    /// Draws a [segmented](Self::segmented) group's current segment with no line around it, its
    /// fill and the theme's raised shadow alone. Without `segmented` it changes nothing. A
    /// theme sets the labels' text with [`TypeScale::segment`](crate::theme::TypeScale::segment)
    /// and the track's height with [`Sizes::segment_height`](crate::theme::Sizes::segment_height).
    ///
    /// ```
    /// use navree_ui::{Button, ButtonGroup, render};
    ///
    /// let mode = ButtonGroup::new("Mode").segmented().flat().children((
    ///     Button::new("Mine").href("/deals/mine").current(true),
    ///     Button::new("Team").href("/deals/team"),
    /// ));
    /// assert!(render(&mode.into()).contains(" data-flat"));
    /// ```
    pub fn flat(mut self) -> Self {
        self.el = self.el.flag("data-flat", true).uses(Uses::LOOKS);
        self
    }

    /// Fills the width, sharing it equally among the buttons. It links the looks stylesheet.
    pub fn block(mut self) -> Self {
        self.el = self.el.flag("data-block", true).uses(Uses::LOOKS);
        self
    }

    /// Adds buttons.
    pub fn children(mut self, children: impl IntoNodes) -> Self {
        self.el = self.el.child(children);
        self
    }

    fn into_node(self) -> Node {
        self.el.into()
    }
}

/// A two-state button. It is a checkbox underneath, so it posts with its form,
/// keeps its state with no script and has the keyboard of a checkbox.
#[derive(Clone, Debug)]
#[must_use]
pub struct Toggle {
    input: Element,
    label: Node,
    start: Option<Icon>,
    size: Size,
    el: Element,
}

impl Toggle {
    /// A toggle posting as `name`.
    pub fn new(name: impl Into<String>, label: impl Into<Node>) -> Self {
        Self {
            input: el("input")
                .attr("type", "checkbox")
                .attr("name", name.into()),
            label: label.into(),
            start: None,
            size: Size::Md,
            el: el("label").slot("toggle"),
        }
    }

    /// Starts on.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.input = self.input.flag("checked", pressed);
        self
    }

    /// Disables it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.input = self.input.flag("disabled", disabled);
        self
    }

    /// Adds an icon.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.start = Some(glyph);
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    fn into_node(self) -> Node {
        self.el
            .attr_opt("data-size", self.size.as_str())
            .children((self.input, self.start.map(icon), self.label))
            .into()
    }
}

/// A button that posts on its own to toggle a state on or off (star, pin, follow): a ghost
/// submit button with `aria-pressed` that posts to `action` through the page's one post form.
///
/// It names the post form (`form="ui-post"`) with `formaction`, the way a menu's post items
/// do, so it works with JavaScript off, never nests a form inside another, and carries the
/// session's CSRF token from the page's post form ([`View::csrf`](crate::View::csrf), or the
/// app shell's request). The pressed state is written as `aria-pressed="true"` or
/// `aria-pressed="false"`, so assistive technology announces it and a theme can style it.
///
/// ```
/// use navree_ui::{ToggleButton, icons, render};
///
/// let star = ToggleButton::post("/contacts/42/star", true)
///     .icon(icons::STAR)
///     .label("Starred");
/// let html = render(&star.into());
/// assert!(html.contains(r#"form="ui-post" formaction="/contacts/42/star" formmethod="post""#));
/// assert!(html.contains(r#"aria-pressed="true""#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct ToggleButton {
    action: Href,
    pressed: bool,
    label: Option<Node>,
    aria_label: Option<String>,
    glyph: Option<Icon>,
    size: Size,
    disabled: bool,
    el: Element,
}

impl ToggleButton {
    /// A toggle button that posts to `action`, starting pressed when `pressed` is true.
    pub fn post(action: impl Into<Href>, pressed: bool) -> Self {
        Self {
            action: action.into(),
            pressed,
            label: None,
            aria_label: None,
            glyph: None,
            size: Size::Md,
            disabled: false,
            el: el("button").slot("button"),
        }
    }

    /// Sets the button's visible label.
    pub fn label(mut self, label: impl Into<Node>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the accessible label, for an icon-only toggle button with no visible text.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Adds an icon before the label.
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// Sets the button's size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Disables the button: it then names no post form, so it posts nothing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn into_node(self) -> Node {
        let icon_only = self.label.is_none() && self.glyph.is_some();
        let button = self
            .el
            .attr("data-variant", "ghost")
            .attr_opt("data-size", self.size.as_str())
            .flag("data-icon-only", icon_only)
            .flag("data-toggle", true)
            .attr("type", "submit");
        let button = if self.disabled {
            button.flag("disabled", true)
        } else {
            button
                .attr("form", POST_FORM)
                .attr("formaction", self.action)
                .attr("formmethod", "post")
        };
        button
            .attr("aria-pressed", if self.pressed { "true" } else { "false" })
            .attr_opt("aria-label", self.aria_label)
            .uses(Uses::LOOKS)
            .children((self.glyph.map(icon), self.label))
            .into()
    }
}

root_methods!(Button, ButtonGroup, Toggle, ToggleButton);
into_node!(Button, ButtonGroup, Toggle, ToggleButton);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons;
    use crate::render::{measure, render};

    #[test]
    fn inline_marks_link_buttons_only_and_links_looks() {
        let link: Node = Button::new("Acme")
            .variant(ButtonVariant::Link)
            .href("/orgs/1")
            .inline()
            .into();
        let html = render(&link);
        assert_eq!(
            html,
            r#"<a data-slot="button" data-variant="link" data-inline href="/orgs/1">Acme</a>"#
        );
        assert!(measure(&link).uses.has(Uses::LOOKS));

        // Call order does not matter.
        let before: Node = Button::new("Acme")
            .inline()
            .variant(ButtonVariant::Link)
            .href("/orgs/1")
            .into();
        assert_eq!(render(&before), html);

        // Non-link buttons ignore inline and stay unchanged.
        let primary: Node = Button::primary("Save").inline().into();
        assert!(!render(&primary).contains("data-inline"));
        assert!(!measure(&primary).uses.has(Uses::LOOKS));

        // Plain link buttons without inline stay unchanged.
        let plain: Node = Button::new("Acme")
            .variant(ButtonVariant::Link)
            .href("/orgs/1")
            .into();
        assert!(!render(&plain).contains("data-inline"));
        assert!(!measure(&plain).uses.has(Uses::LOOKS));
    }

    #[test]
    fn toggle_button_posts_through_the_page_post_form_with_aria_pressed() {
        let on: Node = ToggleButton::post("/items/1/star", true)
            .icon(icons::STAR)
            .label("Starred")
            .size(Size::Sm)
            .into();
        let html = render(&on);
        assert!(
            html.starts_with(
                r#"<button data-slot="button" data-variant="ghost" data-size="sm" data-toggle type="submit" form="ui-post" formaction="/items/1/star" formmethod="post" aria-pressed="true""#
            ),
            "{html}"
        );
        assert!(html.ends_with("Starred</button>"), "{html}");
        assert!(!html.contains("<form"), "{html}");
        let found = measure(&on);
        assert!(found.uses.has(Uses::LOOKS));
        assert!(found.posts, "the page must draw its post form");

        let off = render(
            &ToggleButton::post("/items/1/star", false)
                .icon(icons::STAR)
                .aria_label("Star")
                .into(),
        );
        assert!(off.contains(r#"aria-pressed="false""#), "{off}");
        assert!(off.contains("data-icon-only"), "{off}");
        assert!(off.contains(r#"aria-label="Star""#), "{off}");

        let disabled: Node = ToggleButton::post("/items/1/star", false)
            .label("Star")
            .disabled(true)
            .into();
        let html = render(&disabled);
        assert!(html.contains(" disabled"), "{html}");
        assert!(
            !html.contains("formaction") && !html.contains("ui-post"),
            "{html}"
        );
        assert!(!measure(&disabled).posts);
    }
}
