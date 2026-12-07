//! [`Bell`]: the notification bell button and the popover it opens.

use std::borrow::Cow;

use super::{PopupAlign, Side, icon, root_methods};
use crate::icons;
use crate::node::{Element, IntoNodes, Node, Uses, el, into_node};

/// A 32 px square bell button in the soft accent tone that opens a popover with notifications.
///
/// When [`unread`](Self::unread) is greater than zero, the button draws an 8 px dot in the
/// warning tone at its top end and includes the unread count in its accessible name
/// (`"Notifications, 3 unread"`).
///
/// ```
/// use navree_ui::components::Bell;
/// use navree_ui::render;
///
/// let html = render(
///     &Bell::new("alerts")
///         .unread(3)
///         .body("Three updates waiting.")
///         .into(),
/// );
/// assert!(html.contains(r#"data-slot="bell""#));
/// assert!(html.contains(r#"aria-label="Notifications, 3 unread""#));
/// assert!(html.contains(r#"data-slot="bell-dot""#));
/// assert!(html.contains(r#"popovertarget="alerts""#));
/// assert!(html.contains(r#"id="alerts" popover="auto""#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Bell {
    el: Element,
    pop_id: String,
    unread: usize,
    label: Cow<'static, str>,
    side: Side,
    align: PopupAlign,
    body: Vec<Node>,
}

root_methods!(Bell);

impl Bell {
    /// A bell button that opens the popover with the id `id`.
    ///
    /// ```
    /// use navree_ui::components::Bell;
    /// use navree_ui::render;
    ///
    /// let html = render(&Bell::new("alerts").into());
    /// assert!(html.contains(r#"aria-label="Notifications""#));
    /// assert!(!html.contains(r#"data-slot="bell-dot""#));
    /// ```
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            el: el("button").slot("bell"),
            pop_id: id.into(),
            unread: 0,
            label: Cow::Borrowed("Notifications"),
            side: Side::Bottom,
            align: PopupAlign::End,
            body: Vec::new(),
        }
    }

    /// Sets how many unread notifications there are. When greater than zero, the dot is
    /// drawn and the count is included in the button's accessible name.
    ///
    /// ```
    /// use navree_ui::components::Bell;
    /// use navree_ui::render;
    ///
    /// let html = render(&Bell::new("alerts").unread(5).into());
    /// assert!(html.contains(r#"aria-label="Notifications, 5 unread""#));
    /// assert!(html.contains(r#"data-slot="bell-dot""#));
    /// ```
    pub fn unread(mut self, count: usize) -> Self {
        self.unread = count;
        self
    }

    /// Sets the accessible name of the bell button (before the unread count) and of the
    /// popover dialog it opens. Defaults to `"Notifications"`.
    ///
    /// ```
    /// use navree_ui::components::Bell;
    /// use navree_ui::render;
    ///
    /// let html = render(&Bell::new("alerts").label("Alerts").unread(2).into());
    /// assert!(html.contains(r#"aria-label="Alerts, 2 unread""#));
    /// assert!(html.contains(r#"aria-label="Alerts""#));
    /// ```
    pub fn label(mut self, label: impl Into<Cow<'static, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Adds content to the popover opened by the bell.
    ///
    /// ```
    /// use navree_ui::components::Bell;
    /// use navree_ui::render;
    ///
    /// let html = render(&Bell::new("alerts").body("All caught up.").into());
    /// assert!(html.contains("All caught up."));
    /// ```
    pub fn body(mut self, body: impl IntoNodes) -> Self {
        body.push_into(&mut self.body);
        self
    }

    /// Sets the side of the button the popover opens on. Defaults to [`Side::Bottom`].
    ///
    /// ```
    /// use navree_ui::components::Bell;
    /// use navree_ui::{Side, render};
    ///
    /// let html = render(&Bell::new("alerts").side(Side::Top).into());
    /// assert!(html.contains(r#"data-side="top""#));
    /// ```
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Sets how the popover aligns along its side. Defaults to [`PopupAlign::End`].
    ///
    /// ```
    /// use navree_ui::components::Bell;
    /// use navree_ui::{PopupAlign, render};
    ///
    /// let html = render(&Bell::new("alerts").align(PopupAlign::Start).into());
    /// assert!(html.contains(r#"data-align="start""#));
    /// ```
    pub fn align(mut self, align: PopupAlign) -> Self {
        self.align = align;
        self
    }

    fn into_node(self) -> Node {
        let name: Cow<'static, str> = if self.unread > 0 {
            Cow::Owned(format!("{}, {} unread", self.label, self.unread))
        } else {
            self.label.clone()
        };
        let trigger = self
            .el
            .attr("type", "button")
            .attr("popovertarget", self.pop_id.clone())
            .attr("aria-haspopup", "dialog")
            .attr("aria-label", name)
            .uses(Uses::OVERLAY.with(Uses::SHELL_PARTS))
            .children((
                icon(icons::BELL),
                (self.unread > 0).then(|| el("span").slot("bell-dot").attr("aria-hidden", "true")),
            ));
        let popup = el("div")
            .slot("popover-content")
            .attr("id", self.pop_id)
            .attr("popover", "auto")
            .attr("role", "dialog")
            .attr("tabindex", -1_i64)
            .flag("autofocus", true)
            .attr("aria-label", self.label)
            .flag("data-ui-place", true)
            .attr("data-side", self.side.as_str())
            .attr_opt("data-align", self.align.as_str())
            .uses(Uses::OVERLAY)
            .child(self.body);
        Node::list((trigger, popup))
    }
}

into_node!(Bell);
