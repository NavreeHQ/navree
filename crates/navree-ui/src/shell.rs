//! The application shell: a sidebar (docked, inset or floating, collapsing to
//! icons by default) or links in the top bar, a top bar and the page. [`Shell`]
//! is the app's one definition; [`AppShell`] is it applied to a request;
//! [`AppPage`] is what a handler returns.
//!
//! Provenance: the anatomy follows shadcn/ui's Sidebar (MIT). See THIRD_PARTY.md.

use std::borrow::Cow;
use std::sync::Arc;

use http::header::{COOKIE, HeaderValue, InvalidHeaderValue};
use http::request::Parts;
use http::{HeaderMap, StatusCode};
use navree_http::extract::urlencoded;
use navree_http::extract::{FromRequestParts, Scoped};
use navree_http::response::{IntoResponse, Response};

use crate::app_files::{AppFont, AppSheet};
use crate::components::{
    Avatar, Badge, Breadcrumb, Button, ButtonVariant, Crumb, Meta, Presence, RecordPager,
    Separator, Size, Steps, Toast, Toaster, icon,
};
use crate::form::csrf_field;
use crate::html::Href;
use crate::icons::{self, Icon};
use crate::node::{Element, IntoNodes, Node, Uses, el};
use crate::op::ToastTone;
use crate::select::{Command, CommandGroup, CommandItem};
use crate::theme::{Appearance, Density, Face, Mode, Theme, ThemeMenu, ThemeSetting};
use crate::view::View;

mod contribute;
pub(crate) mod links;
pub use contribute::{
    ModuleBuilderShellExt, NativeClient, NativeFamily, NativeShellPart, NativeShellParts,
    NativeSignIn, ShellNavItem,
};

#[cfg(feature = "native-preview")]
mod native;
#[cfg(feature = "native-preview")]
pub(crate) use native::{PageNote, contributed as native_contributed, routes as native_routes};

/// What a page puts in its sidebar, each the request's or else the shell's own.
#[derive(Clone, Copy)]
struct Slots<'a> {
    /// The person at the foot.
    user: Option<&'a UserMenu>,
    /// What stands in the head row, in place of the brand row.
    head: Option<&'a Node>,
    /// What stands under the brand.
    header: Option<&'a Node>,
    /// The badge at the end of the brand row.
    badge: Option<&'a Node>,
    /// What stands at the foot, above the person.
    footer: Option<&'a Node>,
}

/// The cookie holding a toast for the next page.
pub(crate) const FLASH_COOKIE: &str = "navree_ui_flash";

/// The cookie holding the session's CSRF token, when there is a session.
const CSRF_COOKIE: &str = navree_http::csrf::XSRF_COOKIE;

/// The cookie the runtime sets when the sidebar collapses or expands.
pub const SIDEBAR_COOKIE: &str = "navree_ui_sidebar";

/// Where an app's navigation stands. On phones every layout puts it in a sheet
/// that slides over the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShellLayout {
    /// A sidebar docked to the edge of the window: the default.
    #[default]
    Sidebar,
    /// The sidebar on the frame's colour, and the page in a card beside it.
    Inset,
    /// The sidebar as a card floating over the frame.
    Floating,
    /// The links in the top bar, and no sidebar on wide screens.
    Header,
}

impl ShellLayout {
    /// Every layout.
    pub const ALL: [Self; 4] = [Self::Sidebar, Self::Inset, Self::Floating, Self::Header];

    /// The `data-layout` value, and the id a form posts.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar",
            Self::Inset => "inset",
            Self::Floating => "floating",
            Self::Header => "header",
        }
    }

    /// The name shown.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sidebar => "Sidebar",
            Self::Inset => "Inset",
            Self::Floating => "Floating",
            Self::Header => "Header",
        }
    }

    /// The layout with the id `id`.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|layout| layout.id() == id)
    }
}

/// What the sidebar does when its button or `Ctrl/Cmd+B` folds it, on wide
/// screens. On phones it is always a sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Collapse {
    /// Folds to a rail of icons: the default.
    #[default]
    Icons,
    /// Slides away entirely.
    Offcanvas,
    /// Never folds: no button on wide screens.
    Never,
}

impl Collapse {
    /// The `data-collapse` value.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Icons => "icons",
            Self::Offcanvas => "offcanvas",
            Self::Never => "never",
        }
    }
}

/// How the app's mark is drawn at the start of the brand row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogoStyle {
    /// The mark in a tile of the theme's raised colour, 32 px square: the default.
    #[default]
    Tile,
    /// The mark alone, 22 px, with no tile behind it, and the row 30 px high with room at its
    /// sides: for a mark drawn to stand on the sidebar's own colour.
    Bare,
}

/// The tone a flash holds before its text, success being the plain case. The text
/// is percent-encoded, so its first `:` is always this one.
const fn tone_prefix(tone: ToastTone) -> &'static str {
    match tone {
        ToastTone::Success => "",
        ToastTone::Info => "info:",
        ToastTone::Warning => "warning:",
        ToastTone::Danger => "danger:",
    }
}

/// A cookie that shows `text` in `tone` on the next page, when JavaScript is off.
pub(crate) fn flash_cookie_toned(
    tone: ToastTone,
    text: &str,
) -> Result<HeaderValue, InvalidHeaderValue> {
    let mut value = String::with_capacity(text.len() + 64);
    value.push_str(FLASH_COOKIE);
    value.push('=');
    value.push_str(tone_prefix(tone));
    for byte in text.bytes().take(512) {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                value.push(char::from(byte))
            }
            _ => {
                value.push('%');
                value.push(
                    char::from_digit(u32::from(byte >> 4), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
                value.push(
                    char::from_digit(u32::from(byte & 15), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
            }
        }
    }
    value.push_str("; Path=/; Max-Age=30; SameSite=Lax; HttpOnly");
    HeaderValue::from_str(&value)
}

/// A flash cookie's tone and text.
fn read_flash(value: &str) -> Option<(ToastTone, String)> {
    let (tone, text) = match value.split_once(':') {
        Some(("info", text)) => (ToastTone::Info, text),
        Some(("warning", text)) => (ToastTone::Warning, text),
        Some(("danger", text)) => (ToastTone::Danger, text),
        _ => (ToastTone::Success, value),
    };
    let (_, text) = urlencoded::parse(format!("x={text}").as_bytes())
        .next()
        .map(|(name, text)| (name.into_owned(), text.into_owned()))?;
    Some((tone, text))
}

/// One link in the sidebar.
#[derive(Clone, Debug)]
pub struct NavItem {
    label: Cow<'static, str>,
    href: Href,
    glyph: Option<Icon>,
    count: Option<Cow<'static, str>>,
    sub: Vec<NavItem>,
    prefetch: Prefetch,
    current: Option<bool>,
    flyout: bool,
}

/// When a sidebar link is fetched ahead of a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prefetch {
    /// Never.
    No,
    /// When the pointer rests on it or it takes focus.
    Intent,
    /// As soon as the page is quiet.
    Eager,
}

impl NavItem {
    /// A link. Every top-level item should have an [`icon`](Self::icon): the
    /// collapsed sidebar shows only that.
    pub fn new(label: impl Into<Cow<'static, str>>, href: impl Into<Href>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
            glyph: None,
            count: None,
            sub: Vec::new(),
            prefetch: Prefetch::No,
            current: None,
            flyout: false,
        }
    }

    /// Says whether this is the current page, in place of what the path says. For
    /// links that differ only in their query (a list under several filters), which
    /// the path can't tell apart.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = Some(current);
        self
    }

    /// Fetches this link when the pointer rests on it or it takes focus, so the page
    /// is often there before the click. Nothing is fetched ahead unless asked, link by
    /// link: only ask for a page whose `GET` changes nothing.
    #[must_use]
    pub fn prefetch(mut self) -> Self {
        self.prefetch = Prefetch::Intent;
        self
    }

    /// Fetches this link only when it is clicked, which is the default: undoes
    /// [`prefetch`](Self::prefetch) and [`prefetch_eager`](Self::prefetch_eager).
    #[must_use]
    pub fn no_prefetch(mut self) -> Self {
        self.prefetch = Prefetch::No;
        self
    }

    /// Fetches this link as soon as the page is quiet, with no hover: for the page
    /// users almost always open next. See
    /// [`Element::prefetch_eager`](crate::Element::prefetch_eager) for what it costs.
    #[must_use]
    pub fn prefetch_eager(mut self) -> Self {
        self.prefetch = Prefetch::Eager;
        self
    }

    /// Sets the icon.
    #[must_use]
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// Adds a count at the end.
    #[must_use]
    pub fn count(mut self, count: impl Into<Cow<'static, str>>) -> Self {
        self.count = Some(count.into());
        self
    }

    /// Adds an item below this one.
    #[must_use]
    #[allow(clippy::should_implement_trait, reason = "a sub-item, not subtraction")]
    pub fn sub(mut self, item: NavItem) -> Self {
        self.sub.push(item);
        self
    }

    /// Draws a chevron (`›`) at the end of the item, signalling a submenu or section
    /// reached through it. The link itself works as before.
    ///
    /// ```
    /// use navree_ui::{NavGroup, NavItem, Shell, icons};
    ///
    /// let html = Shell::new("Kesar")
    ///     .group(
    ///         NavGroup::plain()
    ///             .item(NavItem::new("Settings", "/settings").icon(icons::SETTINGS).flyout()),
    ///     )
    ///     .page("Home", "/")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"href="/settings""#));
    /// assert!(html.contains(r#"<span data-slot="sidebar-chevron" aria-hidden="true">"#));
    /// ```
    #[must_use]
    pub fn flyout(mut self) -> Self {
        self.flyout = true;
        self
    }

    /// How well this item's link matches `path`: longer is better.
    fn score(&self, path: &str, home: &str) -> usize {
        let href = self.href.as_str();
        let href = href.split(['?', '#']).next().unwrap_or(href);
        if href == path {
            return href.len() + 1;
        }
        if href != home
            && path
                .strip_prefix(href)
                .is_some_and(|rest| rest.starts_with('/'))
        {
            return href.len();
        }
        0
    }

    fn best(&self, path: &str, home: &str) -> usize {
        self.sub
            .iter()
            .map(|item| item.best(path, home))
            .fold(self.score(path, home), usize::max)
    }

    fn to_node(&self, path: &str, home: &str, best: usize, nested: bool) -> Element {
        let active = self
            .current
            .unwrap_or(best > 0 && self.score(path, home) == best);
        let link = el("a")
            .slot(if nested {
                "sidebar-sub-item"
            } else {
                "sidebar-item"
            })
            .href(self.href.clone())
            .attr("title", self.label.clone())
            .attr_opt("aria-current", active.then_some("page"))
            .flag("data-ui-prefetch", self.prefetch == Prefetch::Intent)
            .attr_opt(
                "data-ui-prefetch",
                (self.prefetch == Prefetch::Eager).then_some("eager"),
            )
            .uses(if self.flyout {
                Uses::SHELL_PARTS
            } else {
                Uses::NONE
            })
            .children((
                self.glyph.map(icon),
                el("span").slot("sidebar-label").child(self.label.clone()),
                self.count
                    .clone()
                    .map(|count| el("span").slot("sidebar-count").child(count)),
                self.flyout.then(|| {
                    el("span")
                        .slot("sidebar-chevron")
                        .attr("aria-hidden", "true")
                        .child(icon(icons::CHEVRON_RIGHT))
                }),
            ));
        let sub = (!self.sub.is_empty()).then(|| {
            el("ul").slot("sidebar-sub").child(
                self.sub
                    .iter()
                    .map(|item| el("li").child(item.to_node(path, home, best, true)))
                    .collect::<Vec<_>>(),
            )
        });
        el("li").children((link, sub))
    }
}

/// A labelled group of links in the sidebar.
#[derive(Clone, Debug)]
pub struct NavGroup {
    label: Option<Cow<'static, str>>,
    items: Vec<NavItem>,
    live: Option<GroupLive>,
    ruled: bool,
    foot: bool,
}

/// Where a live group fetches itself again, and the stream that tells it to; or where a
/// lazy group fetches itself once.
#[derive(Clone, Debug)]
struct GroupLive {
    id: String,
    src: Href,
    stream: Option<Href>,
    event: Option<String>,
    catch_up: bool,
}

impl NavGroup {
    /// A group labelled `label`.
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            label: Some(label.into()),
            items: Vec::new(),
            live: None,
            ruled: false,
            foot: false,
        }
    }

    /// A group with no label.
    pub fn plain() -> Self {
        Self {
            label: None,
            items: Vec::new(),
            live: None,
            ruled: false,
            foot: false,
        }
    }

    /// Draws a dotted rule above an unlabelled group's items, matching the rule beside
    /// labelled groups. Labelled groups keep their label and rule unchanged.
    ///
    /// ```
    /// use navree_ui::{NavGroup, NavItem, Shell};
    ///
    /// let html = Shell::new("Kesar")
    ///     .group(NavGroup::plain().ruled().item(NavItem::new("Reports", "/reports")))
    ///     .page("Home", "/")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<div data-slot="sidebar-group-rule" aria-hidden="true"></div>"#));
    /// ```
    #[must_use]
    pub fn ruled(mut self) -> Self {
        self.ruled = true;
        self
    }

    /// Pins this group to the foot of the sidebar, above the person row, with a dotted rule
    /// above the foot groups. Multiple foot groups stack in the order they are added.
    ///
    /// ```
    /// use navree_ui::{NavGroup, NavItem, Shell, UserMenu};
    ///
    /// let html = Shell::new("Kesar")
    ///     .group(NavGroup::plain().item(NavItem::new("Home", "/")))
    ///     .group(NavGroup::plain().foot().item(NavItem::new("Helpdesk", "/help")))
    ///     .user(UserMenu::new("Meera Nair", "meera@kesar.example"))
    ///     .page("Home", "/")
    ///     .to_view()
    ///     .to_html();
    /// let foot = html.find(r#"data-slot="sidebar-foot-groups""#).unwrap();
    /// let user = html.find(r#"data-slot="sidebar-user""#).unwrap();
    /// assert!(foot < user);
    /// assert!(html[foot..user].contains("Helpdesk"));
    /// ```
    #[must_use]
    pub fn foot(mut self) -> Self {
        self.foot = true;
        self
    }

    /// Adds a link.
    #[must_use]
    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }

    /// Keeps the group's counts current: the group is a region named `id` that fetches
    /// `src` again whenever the server-sent event stream `stream` says `event` (or
    /// anything, with `None`), and takes the element with the same id from the answer. Any
    /// page of the app with this group answers; a page with nothing else in it is cheap.
    /// As with every live region, the stream is only a nudge.
    #[must_use]
    pub fn live(
        mut self,
        id: impl Into<String>,
        src: impl Into<Href>,
        stream: impl Into<Href>,
        event: Option<&'static str>,
    ) -> Self {
        self.live = Some(GroupLive {
            id: id.into(),
            src: src.into(),
            stream: Some(stream.into()),
            event: event
                .filter(|name| crate::table::region::valid_event_name(name))
                .map(str::to_owned),
            catch_up: false,
        });
        self
    }

    /// [`live`](Self::live) on the app's live hub
    /// ([`LiveStream::on`](crate::LiveStream::on)) or any stream, listening for
    /// one name or several.
    #[must_use]
    pub fn live_on(
        mut self,
        id: impl Into<String>,
        src: impl Into<Href>,
        live: impl Into<crate::components::Live>,
    ) -> Self {
        let live = live.into();
        self.live = Some(GroupLive {
            id: id.into(),
            src: src.into(),
            stream: Some(live.src().clone()),
            event: live.event_attr(),
            catch_up: live.catches_up(),
        });
        self
    }

    /// Fetches the group once the page is up: the group is a region named `id` that
    /// fetches `src` after paint and takes the element with the same id from the
    /// answer. For what is slow to know and fine to show late, such as counts beside
    /// the links: the page is drawn without waiting for them.
    /// [`Shell::live_group`] draws the answer.
    #[must_use]
    pub fn lazy(mut self, id: impl Into<String>, src: impl Into<Href>) -> Self {
        self.live = Some(GroupLive {
            id: id.into(),
            src: src.into(),
            stream: None,
            event: None,
            catch_up: false,
        });
        self
    }
}

/// One link in a section's secondary navigation ([`SubNav`]).
#[derive(Clone, Debug)]
pub struct SubNavItem {
    label: Cow<'static, str>,
    href: Href,
    glyph: Option<Icon>,
    caption: Option<Cow<'static, str>>,
    badge: Option<Cow<'static, str>>,
    current: Option<bool>,
}

impl SubNavItem {
    /// A link in a secondary navigation column.
    pub fn new(label: impl Into<Cow<'static, str>>, href: impl Into<Href>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
            glyph: None,
            caption: None,
            badge: None,
            current: None,
        }
    }

    /// Sets the leading icon.
    #[must_use]
    pub fn icon(mut self, glyph: Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// Adds a quiet line beneath the label.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<Cow<'static, str>>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Adds a trailing pill label at the end of the row.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'static, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Overrides whether this item is marked current in place of path matching.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = Some(current);
        self
    }

    fn score(&self, path: &str) -> usize {
        let href = self.href.as_str();
        let href = href.split(['?', '#']).next().unwrap_or(href);
        if href == path {
            return href.len() + 1;
        }
        if href != "/"
            && path
                .strip_prefix(href)
                .is_some_and(|rest| rest.starts_with('/'))
        {
            return href.len();
        }
        0
    }

    fn to_node(&self, path: &str, best: usize) -> Element {
        let active = self.current.unwrap_or(best > 0 && self.score(path) == best);
        let text = el("span").slot("subnav-text").children((
            el("span").slot("subnav-label").child(self.label.clone()),
            self.caption
                .clone()
                .map(|c| el("span").slot("subnav-caption").child(c)),
        ));
        let link = el("a")
            .slot("subnav-item")
            .href(self.href.clone())
            .attr_opt("aria-current", active.then_some("page"))
            .children((
                self.glyph.map(icon),
                text,
                self.badge
                    .clone()
                    .map(|b| el("span").slot("subnav-badge").child(b)),
            ));
        el("li").child(link)
    }
}

/// A labelled or plain group of links in a [`SubNav`].
#[derive(Clone, Debug)]
pub struct SubNavGroup {
    label: Option<Cow<'static, str>>,
    items: Vec<SubNavItem>,
}

impl SubNavGroup {
    /// A group headed `label`.
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            label: Some(label.into()),
            items: Vec::new(),
        }
    }

    /// A group with no heading.
    pub fn plain() -> Self {
        Self {
            label: None,
            items: Vec::new(),
        }
    }

    /// Adds a link to the group.
    #[must_use]
    pub fn item(mut self, item: SubNavItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds links to the group.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = SubNavItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// A secondary navigation column drawn beside the page inside the app shell
/// ([`AppPage::subnav`]): for areas with their own hierarchy of pages (such as a
/// settings area or workspace section).
///
/// ```
/// use navree_ui::{Shell, SubNav, SubNavGroup, SubNavItem, icons};
///
/// let nav = SubNav::new("Settings")
///     .action("All", "/settings")
///     .group(
///         SubNavGroup::new("General")
///             .item(SubNavItem::new("Profile", "/settings/profile").icon(icons::USER)),
///     );
/// let html = Shell::new("Kesar")
///     .page("Profile", "/settings/profile")
///     .subnav(nav)
///     .to_view()
///     .to_html();
/// assert!(html.contains(r#"data-slot="subnav""#));
/// assert!(html.contains(r#"aria-current="page""#));
/// ```
#[derive(Clone, Debug)]
pub struct SubNav {
    label: Cow<'static, str>,
    title: Option<Cow<'static, str>>,
    action: Option<(Cow<'static, str>, Href)>,
    search: Option<(String, Cow<'static, str>)>,
    groups: Vec<SubNavGroup>,
}

impl SubNav {
    /// A secondary navigation column named `label` (used for both `aria-label` and its heading).
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        let label = label.into();
        Self {
            title: Some(label.clone()),
            label,
            action: None,
            search: None,
            groups: Vec::new(),
        }
    }

    /// Sets a visible heading different from the accessible `aria-label`.
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'static, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Omits the visible heading row while keeping the accessible `aria-label`.
    #[must_use]
    pub fn untitled(mut self) -> Self {
        self.title = None;
        self
    }

    /// Adds a trailing link in the heading row (for example, `"All"` back to the section home).
    #[must_use]
    pub fn action(mut self, label: impl Into<Cow<'static, str>>, href: impl Into<Href>) -> Self {
        self.action = Some((label.into(), href.into()));
        self
    }

    /// Adds a search box that opens a filterable command palette over this navigation's items.
    /// The dialog has no global `Ctrl/Cmd+K` binding, so it does not compete with the app's own.
    #[must_use]
    pub fn search(mut self, id: impl Into<String>, label: impl Into<Cow<'static, str>>) -> Self {
        self.search = Some((id.into(), label.into()));
        self
    }

    /// Adds a group of links.
    #[must_use]
    pub fn group(mut self, group: SubNavGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Adds groups of links.
    #[must_use]
    pub fn groups(mut self, groups: impl IntoIterator<Item = SubNavGroup>) -> Self {
        self.groups.extend(groups);
        self
    }

    fn to_node(&self, path: &str) -> Element {
        let best = self
            .groups
            .iter()
            .flat_map(|group| group.items.iter())
            .map(|item| item.score(path))
            .max()
            .unwrap_or(0);
        let head = (self.title.is_some() || self.action.is_some()).then(|| {
            el("div").slot("subnav-head").children((
                self.title
                    .clone()
                    .map(|title| el("h2").slot("subnav-title").child(title)),
                self.action
                    .clone()
                    .map(|(label, href)| el("a").slot("subnav-action").href(href).child(label)),
            ))
        });
        let search = self.search.as_ref().map(|(id, label)| {
            let mut palette = Command::new(id.clone())
                .title(self.label.as_ref())
                .placeholder(label.as_ref())
                .shortcut(false);
            for group in &self.groups {
                let to_cmd = |item: &SubNavItem| {
                    let mut ci = CommandItem::link(item.label.as_ref(), item.href.clone());
                    if let Some(glyph) = item.glyph {
                        ci = ci.icon(glyph);
                    }
                    if let Some(caption) = &item.caption {
                        ci = ci.description(caption.as_ref());
                    }
                    ci
                };
                match &group.label {
                    Some(group_label) => {
                        let mut cg = CommandGroup::new(group_label.as_ref());
                        for item in &group.items {
                            cg = cg.item(to_cmd(item));
                        }
                        palette = palette.group(cg);
                    }
                    None => {
                        for item in &group.items {
                            palette = palette.item(to_cmd(item));
                        }
                    }
                }
            }
            let trigger = el("button")
                .slot("command-field")
                .attr("type", "button")
                .attr("command", "show-modal")
                .attr("commandfor", id.clone())
                .children((
                    icon(icons::SEARCH),
                    el("span").child(label.clone()),
                    el("span")
                        .slot("command-keys")
                        .attr("data-hint", "keyboard")
                        .child(el("kbd").slot("kbd").child("/")),
                ));
            el("div").slot("subnav-search").children((trigger, palette))
        });
        let mut rows: Vec<Element> = Vec::new();
        for group in &self.groups {
            if let Some(label) = &group.label {
                rows.push(
                    el("li")
                        .slot("subnav-group")
                        .attr("role", "presentation")
                        .child(label.clone()),
                );
            }
            for item in &group.items {
                rows.push(item.to_node(path, best));
            }
        }
        el("nav")
            .slot("subnav")
            .attr("aria-label", self.label.clone())
            .uses(Uses::SHELL_PARTS)
            .children((head, search, el("ul").slot("subnav-list").child(rows)))
    }
}

/// The user at the foot of the sidebar: an avatar, name and email, and a menu.
#[derive(Clone, Debug)]
pub struct UserMenu {
    name: Cow<'static, str>,
    email: Cow<'static, str>,
    links: Vec<MenuEntry>,
    avatar: Option<Avatar>,
    chevron: bool,
    sign_out: Option<Href>,
}

/// One line of a [`UserMenu`].
#[derive(Clone, Debug)]
enum MenuEntry {
    Link(Cow<'static, str>, Href),
    Action(Cow<'static, str>, Href),
}

impl UserMenu {
    /// The user `name`.
    pub fn new(name: impl Into<Cow<'static, str>>, email: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            links: Vec::new(),
            avatar: None,
            chevron: true,
            sign_out: None,
        }
    }

    /// Draws `avatar` at the start of the row, in place of the person icon: the person's
    /// initials (`Avatar::initials(name).shape(AvatarShape::Circle)`) or their picture. The
    /// row's name says who it is, so give the avatar the same name.
    ///
    /// ```
    /// use navree_ui::{Avatar, AvatarShape, Shell, UserMenu};
    ///
    /// let html = Shell::new("Agra")
    ///     .user(
    ///         UserMenu::new("Dalbir Oberoi", "Admin")
    ///             .avatar(Avatar::initials("Dalbir Oberoi").shape(AvatarShape::Circle))
    ///             .chevron(false),
    ///     )
    ///     .page("Home", "/")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"aria-label="Dalbir Oberoi" data-initials data-shape="circle">DO</span>"#));
    /// assert!(html.contains(r#"popovertarget="ui-user-menu" aria-haspopup="dialog""#));
    /// ```
    #[must_use]
    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// Draws the chevron at the end of the row (`true`, the default) or not. The row opens the
    /// menu either way, and tells assistive technology that it does.
    #[must_use]
    pub fn chevron(mut self, shown: bool) -> Self {
        self.chevron = shown;
        self
    }

    /// Adds a link to the menu, for a page to read. It isn't fetched ahead of a click.
    /// Something that changes state, such as signing out, is an [`action`](Self::action).
    #[must_use]
    pub fn link(mut self, label: impl Into<Cow<'static, str>>, href: impl Into<Href>) -> Self {
        self.links.push(MenuEntry::Link(label.into(), href.into()));
        self
    }

    /// Adds a button that posts to `href`: signing out, switching workspace. It works
    /// with JavaScript off, carrying the session's token as a field when there is one.
    #[must_use]
    pub fn action(mut self, label: impl Into<Cow<'static, str>>, href: impl Into<Href>) -> Self {
        self.links
            .push(MenuEntry::Action(label.into(), href.into()));
        self
    }

    /// Draws a power icon button at the end of the person row that posts to `href` with the
    /// session's CSRF token when present, named `"Sign out"`.
    ///
    /// ```
    /// use http::HeaderMap;
    /// use navree_ui::{Shell, UserMenu};
    ///
    /// let html = Shell::new("Kesar")
    ///     .for_request("/", &HeaderMap::new())
    ///     .csrf("tok-1")
    ///     .user_menu(
    ///         UserMenu::new("Meera Nair", "meera@kesar.example")
    ///             .chevron(false)
    ///             .sign_out("/sign-out"),
    ///     )
    ///     .page("Home")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"data-slot="sidebar-user-row""#));
    /// assert!(html.contains(r#"data-slot="sidebar-sign-out" method="post" action="/sign-out""#));
    /// assert!(html.contains(r#"aria-label="Sign out""#));
    /// assert!(html.contains(r#"name="_csrf""#));
    /// ```
    #[must_use]
    pub fn sign_out(mut self, href: impl Into<Href>) -> Self {
        self.sign_out = Some(href.into());
        self
    }

    fn to_node(&self, csrf: Option<&str>, side: &'static str) -> Node {
        let trigger = el("button")
            .slot("sidebar-user")
            .attr("type", "button")
            .attr("popovertarget", "ui-user-menu")
            .attr("aria-haspopup", "dialog")
            .attr("title", self.name.clone())
            .children((
                match &self.avatar {
                    Some(avatar) => Node::from(avatar.clone()),
                    None => Avatar::placeholder(self.name.clone().into_owned()).into(),
                },
                el("span").slot("sidebar-user-text").children((
                    el("span")
                        .slot("sidebar-user-name")
                        .child(self.name.clone()),
                    el("span")
                        .slot("sidebar-user-email")
                        .child(self.email.clone()),
                )),
                self.chevron.then(|| icon(icons::CHEVRONS_UP_DOWN)),
            ));
        let row: Node = match &self.sign_out {
            Some(href) => el("div")
                .slot("sidebar-user-row")
                .uses(Uses::SHELL_PARTS)
                .children((
                    trigger,
                    el("form")
                        .slot("sidebar-sign-out")
                        .attr("method", "post")
                        .attr("action", href.clone())
                        .flag("data-ui-form", true)
                        .uses(Uses::CORE.with(Uses::SHELL_PARTS))
                        .children((
                            csrf.map(|token| csrf_field(token.to_owned())),
                            Button::icon_only(icons::POWER, "Sign out")
                                .variant(ButtonVariant::Ghost)
                                .size(Size::Sm)
                                .submit()
                                .attr("title", "Sign out"),
                        )),
                ))
                .into(),
            None => trigger.into(),
        };
        let links: Vec<Element> = self
            .links
            .iter()
            .map(|entry| match entry {
                MenuEntry::Link(label, href) => el("a")
                    .slot("menu-link")
                    .href(href.clone())
                    .child(label.clone()),
                MenuEntry::Action(label, href) => el("form")
                    .attr("method", "post")
                    .attr("action", href.clone())
                    .flag("data-ui-form", true)
                    .uses(Uses::CORE)
                    .children((
                        csrf.map(|token| csrf_field(token.to_owned())),
                        el("button")
                            .slot("menu-link")
                            .attr("type", "submit")
                            .child(label.clone()),
                    )),
            })
            .collect();
        let menu = el("div")
            .slot("popover-content")
            .attr("id", "ui-user-menu")
            .attr("popover", "auto")
            .attr("role", "dialog")
            .attr("tabindex", -1_i64)
            .flag("autofocus", true)
            .attr("aria-label", "Account")
            .flag("data-ui-place", true)
            .attr("data-side", side)
            .attr_opt("data-align", (side == "bottom").then_some("end"))
            .uses(Uses::OVERLAY)
            .child(links);
        Node::list((row, menu))
    }
}

/// The app's one shell definition. Register it as a provider so [`AppShell`]
/// can find it.
///
/// ```
/// use navree_ui::{NavGroup, NavItem, Shell, icons};
///
/// let shell = Shell::new("Cloudworks CRM").context("Production").group(
///     NavGroup::new("Sales").item(NavItem::new("Deals", "/deals").icon(icons::HANDSHAKE)),
/// );
/// let html = shell.page("Deals", "/deals").body("Hello").to_view().to_html();
/// assert!(html.contains(r#"aria-current="page""#));
/// ```
#[derive(Clone, Debug)]
pub struct Shell {
    name: Cow<'static, str>,
    context: Option<Cow<'static, str>>,
    logo: Option<Href>,
    logo_dark: Option<Href>,
    logo_style: LogoStyle,
    badge: Option<Node>,
    head: Option<Node>,
    fold_icon: Icon,
    header_slot: Option<Node>,
    footer_slot: Option<Node>,
    home: Href,
    groups: Vec<NavGroup>,
    user: Option<UserMenu>,
    search: Option<Node>,
    prefetch_home: bool,
    appearance: Appearance,
    themes: Vec<Theme>,
    theme_menu: bool,
    layout: ShellLayout,
    collapse: Collapse,
    toasts: crate::components::ToastPosition,
    app_sheets: Vec<AppSheet>,
    app_fonts: Vec<AppFont>,
    title_template: Option<Cow<'static, str>>,
    /// Whether the [`AppShell`] extractor draws the links modules add.
    contributed: bool,
    /// Optional visual skin name (`portal`, `hub`, `student`, `admin`).
    skin: Option<&'static str>,
    /// Draws the sidebar on the theme's inverse (dark-ink) surface (e.g. super-admin console).
    inverse_sidebar: bool,
}

impl Shell {
    /// A shell for the app `name`.
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            context: None,
            logo: None,
            logo_dark: None,
            logo_style: LogoStyle::Tile,
            badge: None,
            head: None,
            fold_icon: icons::ARROW_LEFT_FROM_LINE,
            header_slot: None,
            footer_slot: None,
            home: Href::from("/"),
            groups: Vec::new(),
            user: None,
            search: None,
            prefetch_home: false,
            appearance: Appearance::default(),
            themes: Theme::BUILT_IN.to_vec(),
            theme_menu: false,
            layout: ShellLayout::Sidebar,
            collapse: Collapse::Icons,
            toasts: crate::components::ToastPosition::BottomEnd,
            app_sheets: Vec::new(),
            app_fonts: Vec::new(),
            title_template: None,
            contributed: false,
            skin: None,
            inverse_sidebar: false,
        }
    }

    /// Applies a semantic shell skin (`portal`, `hub`, `student`, `admin`).
    #[must_use]
    pub fn skin(mut self, skin: &'static str) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Draws the sidebar using the theme's inverse dark-ink tokens (`data-inverse`).
    #[must_use]
    pub fn inverse_sidebar(mut self) -> Self {
        self.inverse_sidebar = true;
        self
    }

    /// Sets how a page's title reads in the browser's tab, `{}` standing for the page's
    /// own: `"{} · Kesar"` makes a page headed "Deals" read "Deals · Kesar". The heading
    /// stays as it is. A template with no `{}` is passed over.
    ///
    /// ```
    /// use navree_ui::Shell;
    ///
    /// let html = Shell::new("Kesar")
    ///     .title_template("{} · Kesar")
    ///     .page("Deals", "/deals")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains("<title>Deals · Kesar</title>"));
    /// assert!(html.contains(r#"<h1 data-slot="page-title">Deals</h1>"#));
    /// ```
    #[must_use]
    pub fn title_template(mut self, template: impl Into<Cow<'static, str>>) -> Self {
        let template = template.into();
        self.title_template = template.contains("{}").then_some(template);
        self
    }

    /// `title` as the browser's tab reads it: through the [title
    /// template](Self::title_template), when there is one.
    pub fn document_title(&self, title: &str) -> String {
        match &self.title_template {
            Some(template) => template.replacen("{}", title, 1),
            None => title.to_owned(),
        }
    }

    /// Links a stylesheet of the app's own on every page of the shell. See
    /// [`View::stylesheet`].
    #[must_use]
    pub fn stylesheet(mut self, sheet: &AppSheet) -> Self {
        if !self.app_sheets.contains(sheet) {
            self.app_sheets.push(*sheet);
        }
        self
    }

    /// Links a typeface of the app's own on every page of the shell. See [`View::font`].
    #[must_use]
    pub fn font(mut self, font: &AppFont) -> Self {
        if !self.app_fonts.contains(font) {
            self.app_fonts.push(*font);
        }
        self
    }

    /// Sets how every page looks unless a workspace, the reader or the URL says
    /// otherwise: the app's default theme and mode. Dark Navree with nothing set.
    #[must_use]
    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// Sets the themes a reader may choose: the [`ThemeMenu`]'s cards, and the
    /// only themes a cookie or the URL can pick. Every built-in by default.
    #[must_use]
    pub fn themes(mut self, themes: impl IntoIterator<Item = Theme>) -> Self {
        self.themes = themes.into_iter().collect();
        self
    }

    /// Puts a [`ThemeMenu`] in the top bar, posting to the toolkit's route,
    /// which keeps the reader's choice in a cookie.
    #[must_use]
    pub fn theme_menu(mut self) -> Self {
        self.theme_menu = true;
        self
    }

    /// Sets where the navigation stands: [`ShellLayout::Sidebar`] by default.
    #[must_use]
    pub fn layout(mut self, layout: ShellLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Sets what folding the sidebar does: [`Collapse::Icons`] by default.
    #[must_use]
    pub fn collapse(mut self, collapse: Collapse) -> Self {
        self.collapse = collapse;
        self
    }

    /// The app's default appearance.
    pub fn default_appearance(&self) -> &Appearance {
        &self.appearance
    }

    /// The themes a reader may choose.
    pub fn offered_themes(&self) -> &[Theme] {
        &self.themes
    }

    /// The app's own stylesheets every page of the shell links, in order: what a page drawn
    /// outside the shell (a sign-in page) links to look like the app.
    pub fn stylesheets(&self) -> &[AppSheet] {
        &self.app_sheets
    }

    /// The app's own typefaces every page of the shell links.
    pub fn fonts(&self) -> &[AppFont] {
        &self.app_fonts
    }

    /// Whether the top bar holds a [`ThemeMenu`].
    pub fn has_theme_menu(&self) -> bool {
        self.theme_menu
    }

    /// `setting` with its theme kept only when the app offers it.
    fn offered(&self, mut setting: ThemeSetting) -> ThemeSetting {
        if setting.theme.as_ref().is_some_and(|theme| {
            !self
                .themes
                .iter()
                .any(|offered| offered.short_form() == theme.short_form())
        }) {
            setting.theme = None;
        }
        setting
    }

    /// Where the pages' toasts appear: at the bottom, at the end, unless the app keeps
    /// something there that a toast must not cover, such as a composer's Send button.
    #[must_use]
    pub fn toasts(mut self, position: crate::components::ToastPosition) -> Self {
        self.toasts = position;
        self
    }

    /// Fetches the page the app's name links to when the pointer rests on it or it
    /// takes focus. Off unless asked, as for every link.
    #[must_use]
    pub fn prefetch_home(mut self) -> Self {
        self.prefetch_home = true;
        self
    }

    /// Sets the line below the app's name: a workspace, a plan.
    #[must_use]
    pub fn context(mut self, context: impl Into<Cow<'static, str>>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Draws the picture at `src` as the app's mark, in place of Navree's: a path on
    /// the app, an `https://` URL, or an [`AppImage`](crate::AppImage) the toolkit
    /// serves (`.logo(&MARK)`). It is decorative, beside the app's name.
    #[must_use]
    pub fn logo(mut self, src: impl Into<Href>) -> Self {
        self.logo = Some(src.into());
        self
    }

    /// Draws the picture at `src` as the app's mark in dark mode, in place of the
    /// [`logo`](Self::logo): a mark drawn for a light sidebar that would vanish on a dark one.
    /// A page in light or in dark draws the one it needs; a page that follows the device draws
    /// a `<picture>` whose dark source the browser picks with `prefers-color-scheme`, as
    /// [`Picture::dark`](crate::Picture::dark) does. Without a `logo` it draws nothing.
    ///
    /// ```
    /// use navree_ui::Shell;
    /// use navree_ui::theme::{Appearance, Mode, Theme};
    ///
    /// let shell = Shell::new("Agra").logo("/mark.svg").logo_dark("/mark-dark.svg");
    /// let dark = shell
    ///     .clone()
    ///     .appearance(Appearance::new(Theme::NAVREE, Mode::Dark))
    ///     .page("Deals", "/deals");
    /// assert!(dark.to_view().to_html().contains(r#"<img src="/mark-dark.svg" alt="">"#));
    /// ```
    #[must_use]
    pub fn logo_dark(mut self, src: impl Into<Href>) -> Self {
        self.logo_dark = Some(src.into());
        self
    }

    /// Sets how the mark is drawn: in a tile ([`LogoStyle::Tile`], the default) or alone
    /// ([`LogoStyle::Bare`]).
    #[must_use]
    pub fn logo_style(mut self, style: LogoStyle) -> Self {
        self.logo_style = style;
        self
    }

    /// Puts `badge` at the end of the brand row, in place of the [context](Self::context)
    /// line: a marker such as "Internal" or "Staging"
    /// (`Badge::new("Internal").variant(BadgeVariant::Solid)`). It hides with the app's name
    /// when the sidebar folds to its icons. [`AppShell::badge`] sets one for a request, in
    /// place of this one.
    #[must_use]
    pub fn badge(mut self, badge: Badge) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Puts `node` as the sidebar head's title in place of the brand row (logo and app name),
    /// with the collapse toggle at its end when [`Collapse`] allows folding. When set, the top
    /// bar drops its own fold button and divider, and is omitted altogether on pages that have
    /// no crumbs, top-bar content or top-bar actions. [`AppShell::head`] sets one for a request,
    /// in place of this one.
    ///
    /// ```
    /// use navree_ui::Shell;
    ///
    /// let html = Shell::new("Northwind")
    ///     .head("Northwind HQ")
    ///     .page("Orders", "/orders")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"data-slot="sidebar-head""#));
    /// assert!(html.contains("Northwind HQ"));
    /// assert!(!html.contains(r#"data-slot="sidebar-brand""#));
    /// // Nothing in the page's bar: it is drawn for phones only, for the fold button.
    /// assert!(html.contains(r#"<header data-slot="topbar" data-head data-phone-only>"#));
    /// ```
    #[must_use]
    pub fn head(mut self, node: impl Into<Node>) -> Self {
        self.head = Some(node.into());
        self
    }

    /// Sets the icon drawn on the sidebar head's collapse toggle (`arrow-left-from-line`
    /// by default, mirrored horizontally when folded to its icon rail).
    ///
    /// ```
    /// use navree_ui::{Shell, icons};
    ///
    /// let html = Shell::new("Northwind")
    ///     .head("Northwind HQ")
    ///     .fold_icon(icons::PANEL_LEFT_CLOSE)
    ///     .page("Orders", "/orders")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(icons::PANEL_LEFT_CLOSE.shapes()));
    /// ```
    #[must_use]
    pub fn fold_icon(mut self, glyph: Icon) -> Self {
        self.fold_icon = glyph;
        self
    }

    /// Puts `slot` in the sidebar's header, under the app's name: a workspace switcher.
    /// [`AppShell::header_slot`] sets one for a request, in place of this one. It hides
    /// with the names when the sidebar folds to its icons.
    #[must_use]
    pub fn header_slot(mut self, slot: impl Into<Node>) -> Self {
        self.header_slot = Some(slot.into());
        self
    }

    /// Puts `slot` in the sidebar's foot, above the person: a tile with the plan's seats
    /// and a button to add some. [`AppShell::footer_slot`] sets one for a request, in place of
    /// this one. It hides with the names when the sidebar folds to its icons.
    #[must_use]
    pub fn footer_slot(mut self, slot: impl Into<Node>) -> Self {
        self.footer_slot = Some(slot.into());
        self
    }

    /// Sets where the app's name links to, and which link only matches itself.
    #[must_use]
    pub fn home(mut self, home: impl Into<Href>) -> Self {
        self.home = home.into();
        self
    }

    /// Adds a group of links.
    #[must_use]
    pub fn group(mut self, group: NavGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Adds groups of links.
    ///
    /// ```
    /// use navree_ui::{NavGroup, NavItem, Shell};
    ///
    /// let shell = Shell::new("Kesar").groups([
    ///     NavGroup::new("Sales").item(NavItem::new("Deals", "/deals")),
    ///     NavGroup::new("System").item(NavItem::new("Settings", "/settings")),
    /// ]);
    /// let html = shell.page("Deals", "/deals").to_view().to_html();
    /// assert!(html.contains("Sales") && html.contains("System"));
    /// ```
    #[must_use]
    pub fn groups(mut self, groups: impl IntoIterator<Item = NavGroup>) -> Self {
        self.groups.extend(groups);
        self
    }

    /// Adds the links modules contribute with `m.nav_item`, after the shell's own groups,
    /// each shown only to readers who hold its permission. Off unless called.
    ///
    /// The `AppShell` extractor draws them. `Shell::page` and `Shell::for_request`, which
    /// have no request to ask, draw only the shell's own groups.
    ///
    /// ```
    /// use navree_ui::{NavGroup, NavItem, Shell};
    ///
    /// let shell = Shell::new("Kesar")
    ///     .group(NavGroup::new("Sales").item(NavItem::new("Deals", "/deals")))
    ///     .contributed();
    /// let html = shell.page("Deals", "/deals").to_view().to_html();
    /// assert!(html.contains(r#"href="/deals" title="Deals" aria-current="page""#));
    /// ```
    #[must_use]
    pub fn contributed(mut self) -> Shell {
        self.contributed = true;
        self
    }

    /// Sets the user at the foot.
    #[must_use]
    pub fn user(mut self, user: UserMenu) -> Self {
        self.user = Some(user);
        self
    }

    /// Adds search to the top bar.
    #[must_use]
    pub fn search(mut self, search: impl Into<Node>) -> Self {
        self.search = Some(search.into());
        self
    }

    /// A page of this shell at `path`, for use without the [`AppShell`] extractor.
    pub fn page(&self, title: impl Into<Cow<'static, str>>, path: impl Into<String>) -> AppPage {
        let appearance = self.appearance.clone();
        AppPage::new(
            Arc::new(self.clone()),
            title.into(),
            path.into(),
            false,
            None,
            None,
        )
        .appearance(appearance)
    }

    /// This shell applied to a request: which link is active, whether the sidebar is
    /// collapsed, a toast left for this page, the reader's theme. It is what the
    /// [`AppShell`] extractor does for the app's own `Shell`, for a module that
    /// serves pages of its own and has no business registering one for the whole
    /// app (a debugging tool). A `?` in `path` starts its query.
    pub fn for_request(&self, path: impl Into<String>, headers: &HeaderMap) -> AppShell {
        let path = path.into();
        let (path, query) = match path.split_once('?') {
            Some((path, query)) => (path.to_owned(), Some(query.to_owned())),
            None => (path, None),
        };
        AppShell::read(Arc::new(self.clone()), path, query, headers)
    }

    /// The app's mark, as a page in `mode` draws it, and whether it is a `<picture>` of a
    /// light and a dark mark.
    fn mark(&self, mode: Mode) -> (Node, bool) {
        let img = |src: &Href| Node::from(el("img").attr("src", src.clone()).attr("alt", ""));
        match (&self.logo, &self.logo_dark) {
            (None, _) => (Node::Static(LOGO), false),
            (Some(light), None) => (img(light), false),
            (Some(_), Some(dark)) if mode == Mode::Dark => (img(dark), false),
            (Some(light), Some(_)) if mode == Mode::Light => (img(light), false),
            (Some(light), Some(dark)) => (
                el("picture")
                    .children((
                        el("source")
                            .attr("media", "(prefers-color-scheme: dark)")
                            .attr("srcset", candidate(dark)),
                        img(light),
                    ))
                    .into(),
                true,
            ),
        }
    }

    /// The app's mark and name, linking home, as a page in `mode` draws them, with `badge` at
    /// the end of the row in place of the context line.
    fn brand(&self, mode: Mode, badge: Option<&Node>) -> Element {
        let bare = self.logo_style == LogoStyle::Bare;
        let (mark, picture) = self.mark(mode);
        el("a")
            .slot("sidebar-brand")
            .href(self.home.clone())
            .attr("title", self.name.clone())
            .flag("data-ui-prefetch", self.prefetch_home)
            .attr_opt("data-logo", bare.then_some("bare"))
            .uses(if bare || picture || badge.is_some() {
                Uses::SHELL_PARTS
            } else {
                Uses::NONE
            })
            .children((
                el("span").slot("sidebar-logo").child(mark),
                el("span").slot("sidebar-brand-text").children((
                    el("span")
                        .slot("sidebar-brand-name")
                        .child(self.name.clone()),
                    self.context
                        .clone()
                        .filter(|_| badge.is_none())
                        .map(|context| el("span").slot("sidebar-brand-context").child(context)),
                )),
                badge.cloned(),
            ))
    }

    /// How well the best link matches `path`.
    fn best(&self, path: &str) -> usize {
        let home = self.home.as_str();
        self.groups
            .iter()
            .flat_map(|group| &group.items)
            .map(|item| item.best(path, home))
            .max()
            .unwrap_or(0)
    }

    /// One group of the sidebar, its link for `path` marked: the sidebar draws each this
    /// way, and a live or lazy group's source answers with it.
    fn group_node(&self, group: &NavGroup, path: &str, best: usize) -> Element {
        let home = self.home.as_str();
        let mut div = el("div").slot("sidebar-group");
        if let Some(live) = &group.live {
            div = div.attr("id", live.id.clone());
        }
        // A source that is not on this site, or `#`, is none: the group is drawn as it is and
        // never fetched, so nothing that goes with a source is written.
        if let Some((live, src)) = group
            .live
            .as_ref()
            .and_then(|live| crate::table::region::region_source(&live.src).map(|src| (live, src)))
        {
            div = div
                .flag("data-ui-region", true)
                .attr("data-ui-src", src)
                .attr_opt("data-ui-live-src", live.stream.clone())
                .attr_opt("data-ui-live-event", live.event.clone())
                .flag("data-ui-live-catch-up", live.catch_up)
                .flag("data-ui-lazy", live.stream.is_none())
                .uses(if live.stream.is_some() {
                    Uses::CORE.with(Uses::LIVE)
                } else {
                    Uses::CORE
                });
        }
        let label = match &group.label {
            Some(label) => Some(el("p").slot("sidebar-group-label").child(label.clone())),
            None if group.ruled => Some(
                el("div")
                    .slot("sidebar-group-rule")
                    .attr("aria-hidden", "true")
                    .uses(Uses::SHELL_PARTS),
            ),
            None => None,
        };
        div.children((
            label,
            el("ul").slot("sidebar-menu").child(
                group
                    .items
                    .iter()
                    .map(|item| item.to_node(path, home, best, false))
                    .collect::<Vec<_>>(),
            ),
        ))
    }

    /// The live or lazy group named `id`, drawn as the sidebar draws it at `path`: what
    /// the group's source answers with, as a fragment. `None` when no group has the id.
    ///
    /// ```
    /// use navree_ui::{NavGroup, NavItem, Shell, render};
    ///
    /// let shell = |count: Option<&'static str>| {
    ///     let mut deals = NavItem::new("Deals", "/deals");
    ///     if let Some(count) = count {
    ///         deals = deals.count(count);
    ///     }
    ///     Shell::new("Agra").group(NavGroup::new("Sales").item(deals).lazy("menu", "/menu"))
    /// };
    /// let page = shell(None).page("Deals", "/deals").to_view().to_html();
    /// assert!(page.contains(r#"id="menu" data-ui-region data-ui-src="/menu" data-ui-lazy"#));
    /// let answer = render(&shell(Some("12")).live_group("menu", "/deals").unwrap());
    /// assert!(answer.contains(r#"<span data-slot="sidebar-count">12</span>"#));
    /// ```
    pub fn live_group(&self, id: &str, path: &str) -> Option<Node> {
        let group = self
            .groups
            .iter()
            .find(|group| group.live.as_ref().is_some_and(|live| live.id == id))?;
        Some(self.group_node(group, path, self.best(path)).into())
    }

    fn sidebar(
        &self,
        path: &str,
        csrf: Option<&str>,
        footer: bool,
        collapsed: bool,
        mode: Mode,
        slots: Slots<'_>,
    ) -> Element {
        let Slots {
            user,
            head,
            header: slot,
            badge,
            footer: foot,
        } = slots;
        let header = match head {
            Some(node) => el("div")
                .slot("sidebar-head")
                .uses(Uses::SHELL_PARTS)
                .children((
                    el("div").slot("sidebar-head-title").child(node.clone()),
                    (self.collapse != Collapse::Never).then(|| {
                        Button::icon_only(self.fold_icon, "Toggle sidebar")
                            .variant(ButtonVariant::Ghost)
                            .size(Size::Sm)
                            .attr("data-ui-sidebar-trigger", "")
                            .attr("aria-expanded", if collapsed { "false" } else { "true" })
                    }),
                )),
            None => self.brand(mode, badge),
        };
        let best = self.best(path);
        let groups: Vec<Element> = self
            .groups
            .iter()
            .filter(|group| !group.foot)
            .map(|group| self.group_node(group, path, best))
            .collect();
        let foot_groups: Vec<Element> = self
            .groups
            .iter()
            .filter(|group| group.foot)
            .map(|group| self.group_node(group, path, best))
            .collect();
        el("aside")
            .slot("sidebar")
            .flag("data-inverse", self.inverse_sidebar)
            .attr("aria-label", "Sidebar")
            .children((
                el("div").slot("sidebar-header").children((
                    header,
                    slot.cloned()
                        .map(|slot| el("div").slot("sidebar-header-slot").child(slot)),
                )),
                el("nav")
                    .slot("sidebar-content")
                    .attr("aria-label", "Main")
                    .child(groups),
                {
                    let user = user.filter(|_| footer);
                    (user.is_some() || foot.is_some() || !foot_groups.is_empty()).then(|| {
                        el("div").slot("sidebar-footer").children((
                            (!foot_groups.is_empty()).then(|| {
                                el("nav")
                                    .slot("sidebar-foot-groups")
                                    .attr("aria-label", "Secondary")
                                    .uses(Uses::SHELL_PARTS)
                                    .child(foot_groups)
                            }),
                            foot.cloned().map(|foot| {
                                el("div")
                                    .slot("sidebar-footer-slot")
                                    .uses(Uses::SHELL_PARTS)
                                    .child(foot)
                            }),
                            user.map(|user| user.to_node(csrf, "right")),
                        ))
                    })
                },
            ))
    }

    /// The navigation in a row, for the top bar of [`ShellLayout::Header`]: the
    /// links of a group with no label, and a menu for each labelled group, so the
    /// bar stays short. An item with items below it opens them in a menu too.
    fn topnav(&self, path: &str) -> Element {
        let home = self.home.as_str();
        let best = self.best(path);
        let here = |item: &NavItem| {
            item.current
                .unwrap_or(best > 0 && item.score(path, home) == best)
        };
        let within = |item: &NavItem| here(item) || item.sub.iter().any(&here);
        let link = |item: &NavItem, slot: &'static str| {
            el("a")
                .slot(slot)
                .href(item.href.clone())
                .attr_opt("aria-current", here(item).then_some("page"))
                .flag("data-ui-prefetch", item.prefetch == Prefetch::Intent)
                .children((item.glyph.map(icon), el("span").child(item.label.clone())))
        };
        let menu = |id: String,
                    label: Cow<'static, str>,
                    glyph: Option<Icon>,
                    active: bool,
                    links: Vec<Element>| {
            el("li").children((
                el("button")
                    .slot("topnav-item")
                    .attr("type", "button")
                    .attr("popovertarget", id.clone())
                    .flag("data-active", active)
                    .children((
                        glyph.map(icon),
                        el("span").child(label.clone()),
                        icon(icons::CHEVRON_DOWN),
                    )),
                el("div")
                    .slot("popover-content")
                    .attr("id", id)
                    .attr("popover", "auto")
                    .attr("aria-label", label)
                    .attr("tabindex", -1_i64)
                    .flag("data-ui-place", true)
                    .attr("data-side", "bottom")
                    .attr("data-align", "start")
                    .uses(Uses::OVERLAY)
                    .child(el("ul").slot("topnav-sub").child(links)),
            ))
        };
        // An item and the items below it, as rows of a menu.
        let rows = |item: &NavItem| -> Vec<Element> {
            std::iter::once(el("li").child(link(item, "menu-link")))
                .chain(item.sub.iter().map(|sub| {
                    el("li")
                        .attr("data-nested", "")
                        .child(link(sub, "menu-link"))
                }))
                .collect()
        };
        let mut items: Vec<Element> = Vec::new();
        for (at, group) in self.groups.iter().enumerate() {
            match &group.label {
                Some(label) => {
                    let active = group.items.iter().any(within);
                    let links = group.items.iter().flat_map(rows).collect();
                    items.push(menu(
                        format!("ui-topnav-{at}"),
                        label.clone(),
                        None,
                        active,
                        links,
                    ));
                }
                None => {
                    for (n, item) in group.items.iter().enumerate() {
                        if item.sub.is_empty() {
                            items.push(el("li").child(link(item, "topnav-item")));
                        } else {
                            items.push(menu(
                                format!("ui-topnav-{at}-{n}"),
                                item.label.clone(),
                                item.glyph,
                                within(item),
                                rows(item),
                            ));
                        }
                    }
                }
            }
        }
        el("nav")
            .slot("topnav")
            .attr("aria-label", "Main")
            .child(el("ul").slot("topnav-menu").child(items))
    }
}

/// `href` as the one candidate of a `srcset`, in which a space or a comma would end it.
fn candidate(href: &Href) -> String {
    href.as_str().replace(' ', "%20").replace(',', "%2C")
}

/// The Navree mark, as compile-time markup.
const LOGO: &str = r#"<svg viewBox="0 0 32 32" aria-hidden="true" fill="currentColor"><path d="M1.5 9.5 30.5 7c-.9 2.4-1.9 4.3-3.1 5.7H3.4c-.8-.9-1.4-1.9-1.9-3.2Z"/><path d="M4.4 14.5H26c-1.6 2-3.6 3.3-6.5 3.8H10c-2.4-.5-4.2-1.8-5.6-3.8Z"/><path d="M13 18.3h6.4L16.4 26h-2Z"/></svg>"#;

/// A page in the shell: what a handler returns.
#[derive(Clone, Debug)]
#[must_use]
pub struct AppPage {
    shell: Arc<Shell>,
    title: Cow<'static, str>,
    path: String,
    collapsed: bool,
    flash: Option<(ToastTone, String)>,
    csrf: Option<String>,
    crumbs: Vec<Crumb>,
    prefetch_crumbs: bool,
    actions: Vec<Node>,
    body: Vec<Node>,
    appearance: Appearance,
    layout: ShellLayout,
    sheets: Vec<Theme>,
    density: Option<Density>,
    back: Option<String>,
    theme_locked: bool,
    status: StatusCode,
    /// The request's user menu, in place of the shell's.
    user: Option<UserMenu>,
    /// The request's sidebar head, in place of the shell's.
    head: Option<Node>,
    /// The request's header slot, in place of the shell's.
    header_slot: Option<Node>,
    /// The request's badge in the brand row, in place of the shell's.
    badge: Option<Node>,
    /// The request's footer slot, in place of the shell's.
    footer_slot: Option<Node>,
    app_sheets: Vec<AppSheet>,
    app_fonts: Vec<AppFont>,
    /// What stands in the middle of the top bar for this page.
    topbar: Option<Node>,
    /// The browser tab's title, in place of the heading.
    document_title: Option<Cow<'static, str>>,
    /// Starts from a clean document: see [`fresh`](Self::fresh).
    fresh: bool,
    /// What stands at the end of the top bar for this page, before its search.
    topbar_actions: Vec<Node>,
    /// The breadcrumb's last part, in place of the title.
    current_crumb: Option<Cow<'static, str>>,
    /// Whether the breadcrumb's last part is drawn in the mono face.
    current_crumb_mono: bool,
    /// What stands before the title, inside the heading.
    leading: Option<Node>,
    /// Whether the page header is drawn as a record card.
    record: bool,
    /// Small facts under the title, drawn as a meta list.
    meta: Vec<Meta>,
    /// What stands after the title: badges.
    title_aside: Vec<Node>,
    /// The line under the title.
    subtitle: Option<Node>,
    /// The face the title is drawn in, in place of the theme's.
    title_face: Option<Face>,
    /// The journey drawn inside the record header, under a hairline.
    steps: Option<Node>,
    /// Who else has the record open, at the end of the top bar.
    presence: Option<Node>,
    /// Where the record stands in its list, at the end of the top bar.
    pager: Option<Node>,
    /// Nodes at the end of the page header's title row, after its actions.
    header_end: Vec<Node>,
    /// Secondary section navigation drawn beside the sidebar.
    subnav: Option<SubNav>,
}

impl AppPage {
    fn new(
        shell: Arc<Shell>,
        title: Cow<'static, str>,
        path: String,
        collapsed: bool,
        flash: Option<(ToastTone, String)>,
        csrf: Option<String>,
    ) -> Self {
        Self {
            title,
            path,
            collapsed,
            flash,
            csrf,
            crumbs: Vec::new(),
            prefetch_crumbs: false,
            actions: Vec::new(),
            body: Vec::new(),
            appearance: shell.appearance.clone(),
            layout: shell.layout,
            sheets: Vec::new(),
            density: None,
            back: None,
            theme_locked: false,
            status: StatusCode::OK,
            user: None,
            head: None,
            header_slot: None,
            badge: None,
            footer_slot: None,
            app_sheets: shell.app_sheets.clone(),
            app_fonts: shell.app_fonts.clone(),
            topbar: None,
            document_title: None,
            fresh: false,
            topbar_actions: Vec::new(),
            current_crumb: None,
            current_crumb_mono: false,
            leading: None,
            record: false,
            meta: Vec::new(),
            title_aside: Vec::new(),
            subtitle: None,
            title_face: None,
            steps: None,
            presence: None,
            pager: None,
            header_end: Vec::new(),
            subnav: None,
            shell,
        }
    }

    /// Draws a secondary navigation column beside the page, between the app's sidebar
    /// and the page's top bar and content.
    pub fn subnav(mut self, subnav: SubNav) -> Self {
        self.subnav = Some(subnav);
        self
    }

    /// Draws `steps` inside the page header, under a hairline across its width: the journey the
    /// record has made, at the foot of its [record](Self::record) header, on a quieter ground.
    ///
    /// ```
    /// use navree_ui::{Shell, Step, Steps};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Navdeep Gill", "/leads/241")
    ///     .record()
    ///     .steps(Steps::new("Journey").step(Step::new("Lead").done()).step(Step::new("Admission").current()))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<div data-slot="steps"><ol data-slot="steps-track" aria-label="Journey">"#));
    /// ```
    pub fn steps(mut self, steps: Steps) -> Self {
        self.steps = Some(steps.into());
        self
    }

    /// Puts `presence` at the end of the top bar, before the [pager](Self::pager) and the
    /// [actions](Self::topbar_actions), a thin line between each: who else has the record open.
    ///
    /// ```
    /// use navree_ui::{Avatar, Presence, Shell, Size};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Navdeep Gill", "/leads/241")
    ///     .presence(Presence::new(Avatar::initials("Tanvi Arora").size(Size::Xs).online(), "Tanvi Arora is viewing"))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<span data-slot="presence">"#));
    /// ```
    pub fn presence(mut self, presence: Presence) -> Self {
        self.presence = Some(presence.into());
        self
    }

    /// Puts `pager` at the end of the top bar, after the [presence](Self::presence) and before
    /// the [actions](Self::topbar_actions), a thin line between each: where the record stands in
    /// the list it was opened from, and its keys to the one before and after.
    ///
    /// ```
    /// use navree_ui::{RecordPager, Shell};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Navdeep Gill", "/leads/241")
    ///     .pager(RecordPager::new("5 of 248 in All leads").next("/leads/242", "Next lead", "j"))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<div data-slot="record-pager">"#));
    /// ```
    pub fn pager(mut self, pager: RecordPager) -> Self {
        self.pager = Some(pager.into());
        self
    }

    /// Puts `node` in the middle of the top bar for this page: what belongs to the page
    /// and the request, such as a pager between days that depends on the day shown. It
    /// stands centred in the bar, between the navigation and the bar's own controls, and
    /// stays on phones.
    ///
    /// ```
    /// use navree_ui::{Shell, el};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Today", "/")
    ///     .topbar(el("nav").attr("aria-label", "Day").child("Tue 11 Nov"))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<div data-slot="topbar-center"><nav aria-label="Day">"#));
    /// ```
    pub fn topbar(mut self, node: impl Into<Node>) -> Self {
        self.topbar = Some(node.into());
        self
    }

    /// Puts `actions` at the end of the top bar, before its search and theme menu: a detail
    /// page's buttons ("Export CSV", "Close account"). On a phone too narrow for them they scroll
    /// sideways inside the bar, and the page never does.
    ///
    /// ```
    /// use navree_ui::{Button, Shell};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Order 2041", "/orders/2041")
    ///     .topbar_actions((Button::outline("Refund"), Button::primary("Ship")))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<div data-slot="topbar-actions"><button data-slot="button" data-variant="outline""#));
    /// ```
    pub fn topbar_actions(mut self, actions: impl IntoNodes) -> Self {
        actions.push_into(&mut self.topbar_actions);
        self
    }

    /// Names the breadcrumb's last part, in place of the page's title: "LDH-1" over a page
    /// titled "LDH-1, Ludhiana". The heading and the browser's tab keep the title.
    pub fn current_crumb(mut self, label: impl Into<Cow<'static, str>>) -> Self {
        self.current_crumb = Some(label.into());
        self
    }

    /// Draws the breadcrumb's last part in the mono face: a name that is a code
    /// ("INV-2041"). See [`Breadcrumb::current_mono`].
    pub fn current_crumb_mono(mut self) -> Self {
        self.current_crumb_mono = true;
        self
    }

    /// Puts `node` before the title, inside the heading, vertically centred on the title's
    /// first line (an initials [`Avatar`], an icon).
    ///
    /// ```
    /// use navree_ui::{Avatar, Shell};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Ananya Sharma", "/contacts/1")
    ///     .leading(Avatar::initials("Ananya Sharma"))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<div data-slot="page-leading">"#));
    /// ```
    pub fn leading(mut self, node: impl Into<Node>) -> Self {
        self.leading = Some(node.into());
        self
    }

    /// Marks the page header as a record header (`data-variant="record"`): drawn on the
    /// card surface with a border, card corners, record padding and the theme's `record_title`
    /// step. The title and the badges beside it are one row (`data-slot="page-title-row"`).
    /// From 768 px wide the actions sit in a single row at the end of that row, the subtitle
    /// and [meta](Self::meta) run the full width under both, and the [leading](Self::leading)
    /// slot stands beside the title and the lines under it.
    ///
    /// ```
    /// use navree_ui::{Button, Shell};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Ananya Sharma", "/contacts/1")
    ///     .record()
    ///     .actions(Button::outline("Edit").href("/contacts/1/edit"))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<div data-slot="page-header" data-variant="record">"#));
    /// assert!(html.contains(
    ///     r#"<div data-slot="page-title-row"><h1 data-slot="page-title">Ananya Sharma</h1></div>"#
    /// ));
    /// ```
    pub fn record(mut self) -> Self {
        self.record = true;
        self
    }

    /// Puts a line of [`Meta`] facts under the title, as a sibling `<ul data-slot="meta">`
    /// (never inside the subtitle's `<p>`). When both a [`subtitle`](Self::subtitle) and
    /// `meta` are set, the subtitle comes first.
    ///
    /// ```
    /// use navree_ui::{Meta, Shell, icons};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Ananya Sharma", "/contacts/1")
    ///     .meta([Meta::icon(icons::MAIL, "ananya@acme.test"), Meta::new("Mumbai")])
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<ul data-slot="meta">"#));
    /// ```
    pub fn meta(mut self, items: impl IntoIterator<Item = Meta>) -> Self {
        self.meta.extend(items);
        self
    }

    /// Puts `nodes` after the page's title, on its line and wrapping under it when there is no
    /// room: badges for the state of what the page shows ("Paid", "Annual").
    ///
    /// ```
    /// use navree_ui::{Badge, BadgeVariant, Shell};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("INV-2041", "/invoices/2041")
    ///     .title_aside((Badge::new("Paid").variant(BadgeVariant::Success), Badge::new("Annual")))
    ///     .subtitle("Wholesale · Ludhiana")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"INV-2041</h1><span data-slot="badge" data-variant="success">Paid</span>"#));
    /// assert!(html.contains(r#"<p data-slot="page-subtitle">Wholesale · Ludhiana</p>"#));
    /// ```
    pub fn title_aside(mut self, nodes: impl IntoNodes) -> Self {
        nodes.push_into(&mut self.title_aside);
        self
    }

    /// Puts a line of quieter text under the title: what the page is about, in a few words. It
    /// takes text, or a node that holds more than text: a link, or inline mono text (a
    /// [`Text`](crate::Text) that is [`mono`](crate::Text::mono)) for an id or a code.
    ///
    /// ```
    /// use navree_ui::{Shell, Text};
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Lease", "/leases/1")
    ///     .subtitle(("Started on node ", Text::new("hyd-1-n07").inline().mono()))
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<p data-slot="page-subtitle">Started on node <span data-slot="text" data-mono>hyd-1-n07</span></p>"#));
    /// ```
    pub fn subtitle(mut self, content: impl IntoNodes) -> Self {
        let mut nodes = Vec::new();
        content.push_into(&mut nodes);
        self.subtitle = Some(Node::list(nodes));
        self
    }

    /// Draws the title in `face`, in place of the face the theme's page title takes: a mono
    /// title for a name that is a code.
    pub fn title_face(mut self, face: Face) -> Self {
        self.title_face = Some(face);
        self
    }

    /// Sets the title the browser's tab shows, in place of the heading: a page headed
    /// with a greeting is titled by what it is. The shell's [title
    /// template](Shell::title_template) still applies.
    ///
    /// ```
    /// use navree_ui::Shell;
    ///
    /// let html = Shell::new("Kesar")
    ///     .title_template("{} · Kesar")
    ///     .page("Good evening, Simran", "/")
    ///     .document_title("Today")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains("<title>Today · Kesar</title>"));
    /// assert!(html.contains("Good evening, Simran</h1>"));
    /// ```
    pub fn document_title(mut self, title: impl Into<Cow<'static, str>>) -> Self {
        self.document_title = Some(title.into());
        self
    }

    /// Sets how this page looks, in place of what the app, the workspace and the
    /// reader chose: a preview, say.
    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// Sets where this page's navigation stands, in place of the app's layout.
    pub fn layout(mut self, layout: ShellLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Sets this page's density, in place of its theme's.
    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    /// Links the stylesheet of a theme of your own that a part of the page is
    /// drawn in. See [`View::theme_sheet`].
    pub fn theme_sheet(mut self, theme: &Theme) -> Self {
        self.sheets.push(theme.clone());
        self
    }

    /// Links a stylesheet of the app's own on this page, after the shell's. See
    /// [`View::stylesheet`].
    pub fn stylesheet(mut self, sheet: &AppSheet) -> Self {
        if !self.app_sheets.contains(sheet) {
            self.app_sheets.push(*sheet);
        }
        self
    }

    /// Links a typeface of the app's own on this page, after the shell's. See
    /// [`View::font`].
    pub fn font(mut self, font: &AppFont) -> Self {
        if !self.app_fonts.contains(font) {
            self.app_fonts.push(*font);
        }
        self
    }

    /// The appearance the page is drawn in.
    pub fn current_appearance(&self) -> &Appearance {
        &self.appearance
    }

    /// Sets the status the page answers with (`200` by default): the status of an
    /// error page drawn in the shell.
    pub fn status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    /// Adds a step to the breadcrumb, before this page.
    pub fn crumb(mut self, label: impl Into<Cow<'static, str>>, href: impl Into<Href>) -> Self {
        self.crumbs.push(Crumb::new(label, href));
        self
    }

    /// Adds steps to the breadcrumb, before this page, each with any attributes for its link
    /// ([`Crumb::attr`]): the marks an app measures them by.
    ///
    /// ```
    /// use navree_ui::{Crumb, NavGroup, NavItem, Shell};
    ///
    /// let html = Shell::new("Agra")
    ///     .group(NavGroup::new("Sales").item(NavItem::new("Leads", "/leads")))
    ///     .page("Asha Verma", "/leads/241")
    ///     .crumbs([Crumb::new("Leads", "/leads").attr("data-mark", "crumbs.0")])
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<a href="/leads" data-mark="crumbs.0">Leads</a>"#));
    /// ```
    pub fn crumbs(mut self, crumbs: impl IntoIterator<Item = Crumb>) -> Self {
        self.crumbs.extend(crumbs);
        self
    }

    /// Fetches the breadcrumb's links when the pointer rests on one or it takes focus.
    /// Off unless asked, as for every link.
    pub fn prefetch_crumbs(mut self) -> Self {
        self.prefetch_crumbs = true;
        self
    }

    /// Adds actions beside the page's heading.
    pub fn actions(mut self, actions: impl IntoNodes) -> Self {
        actions.push_into(&mut self.actions);
        self
    }

    /// Puts `nodes` at the end of the page header's title row, after [`actions`](Self::actions):
    /// for controls that sit at the far edge of the heading row, such as presence and a
    /// [`Bell`](crate::components::Bell).
    ///
    /// ```
    /// use navree_ui::components::Bell;
    /// use navree_ui::{Button, Shell};
    ///
    /// let html = Shell::new("Kesar")
    ///     .head("Kesar HQ")
    ///     .page("Orders", "/orders")
    ///     .actions(Button::primary("New order"))
    ///     .header_end(Bell::new("alerts").unread(2))
    ///     .to_view()
    ///     .to_html();
    /// let actions = html.find(r#"data-slot="page-actions""#).unwrap();
    /// let end = html.find(r#"data-slot="page-header-end""#).unwrap();
    /// assert!(actions < end);
    /// assert!(html[end..].contains(r#"data-slot="bell""#));
    /// ```
    pub fn header_end(mut self, nodes: impl IntoNodes) -> Self {
        nodes.push_into(&mut self.header_end);
        self
    }

    /// Adds to the page.
    pub fn body(mut self, body: impl IntoNodes) -> Self {
        body.push_into(&mut self.body);
        self
    }

    /// This page starts from a clean document and keeps the toolkit's strict policy: in an app
    /// with a UI extension, a plugin's island script or an allowed policy source, entering or
    /// leaving it is a full page load, no answer it gives is drawn into a page that is not fresh,
    /// it is served with [`PAGE_CSP`](crate::PAGE_CSP), and no extension mounts on it. In any
    /// other app it does nothing. Mark the pages that take a password, a code or a PIN: see
    /// [`View::fresh`], which this gives the view the page becomes.
    ///
    /// [`Tab::fresh`](crate::Tab::fresh) is another thing: it marks a lazy tab panel that loads
    /// again each time its tab is shown.
    ///
    /// ```
    /// use navree_ui::Shell;
    ///
    /// let html = Shell::new("Kesar")
    ///     .page("Confirm your password", "/account/confirm")
    ///     .fresh()
    ///     .to_view()
    ///     .to_html();
    /// // Outside a request nothing is written.
    /// assert!(!html.contains("data-ui-fresh-page"));
    /// ```
    pub fn fresh(mut self) -> Self {
        self.fresh = true;
        self
    }

    /// The whole document.
    pub fn to_view(self) -> View {
        // A native client draws the chrome itself: its view keeps the page.
        #[cfg(feature = "native-preview")]
        if crate::native::scope::native().is_some() {
            let fresh = self.fresh;
            let view = native::noted(self);
            return if fresh { view.fresh() } else { view };
        }
        self.in_shell()
    }

    /// The page in the app's shell.
    fn in_shell(mut self) -> View {
        let shell = self.shell.clone();
        let crumbs_empty = self.crumbs.is_empty();
        let has_crumbs = !crumbs_empty || self.current_crumb.is_some();
        let mut crumbs = Breadcrumb::new();
        for crumb in std::mem::take(&mut self.crumbs) {
            crumbs = crumbs.crumb(crumb);
        }
        let current = self
            .current_crumb
            .take()
            .unwrap_or_else(|| self.title.clone());
        crumbs = if self.current_crumb_mono {
            crumbs.current_mono(current)
        } else {
            crumbs.current(current)
        };
        if self.prefetch_crumbs {
            crumbs = crumbs.prefetch();
        }
        let header = self.layout == ShellLayout::Header;
        let collapsed = self.collapsed && shell.collapse != Collapse::Never && !header;
        let trigger = Button::icon_only(icons::PANEL_LEFT, "Toggle sidebar")
            .variant(ButtonVariant::Ghost)
            .size(Size::Sm)
            .attr("data-ui-sidebar-trigger", "")
            .attr("aria-expanded", if collapsed { "false" } else { "true" });
        let menu = shell.theme_menu.then(|| {
            let mut menu = ThemeMenu::new(&self.appearance, &shell.themes)
                .back(self.back.clone().unwrap_or_else(|| self.path.clone()));
            // A locked workspace keeps its theme: the reader picks only the mode.
            if self.theme_locked {
                menu = menu.without_themes();
            }
            if let Some(token) = &self.csrf {
                menu = menu.csrf(token.clone());
            }
            menu
        });
        if let Some(menu) = &menu {
            self.sheets.extend(menu.sheets());
        }
        let user = self.user.as_ref().or(shell.user.as_ref());
        let mode = self.appearance.mode();
        let badge = self.badge.as_ref().or(shell.badge.as_ref());
        let head = self.head.as_ref().or(shell.head.as_ref());
        let has_head = head.is_some() && !header;
        let show_topbar = !has_head
            || has_crumbs
            || self.topbar.is_some()
            || !self.topbar_actions.is_empty()
            || self.presence.is_some()
            || self.pager.is_some()
            || shell.search.is_some()
            || menu.is_some();
        // With a head, the fold button is the head's: the bar keeps its own on phones only,
        // where the sidebar is a sheet the head's button cannot open.
        let trigger = if has_head {
            trigger.attr("data-phone-only", crate::node::AttrValue::Flag)
        } else {
            trigger
        };
        let start = Node::list((
            trigger,
            (!header && !has_head).then(Separator::vertical),
            header.then(|| {
                el("div")
                    .slot("topbar-brand")
                    .child(shell.brand(mode, badge))
            }),
            header.then(|| shell.topnav(&self.path)),
            (!header && (!has_head || has_crumbs)).then(|| crumbs.clone()),
        ));
        let actions = std::mem::take(&mut self.topbar_actions);
        let actions = (!actions.is_empty()).then(|| {
            Node::from(
                el("div")
                    .slot("topbar-actions")
                    .uses(Uses::SHELL_PARTS)
                    .child(actions),
            )
        });
        // The presence, the pager and the actions, a thin line between each.
        let mut record_end: Vec<Node> = Vec::new();
        for part in [self.presence.take(), self.pager.take(), actions]
            .into_iter()
            .flatten()
        {
            if !record_end.is_empty() {
                record_end.push(
                    el("span")
                        .slot("topbar-vsep")
                        .attr("aria-hidden", "true")
                        .into(),
                );
            }
            record_end.push(part);
        }
        let end = Node::list((
            record_end,
            shell.search.clone(),
            menu,
            user.filter(|_| header).map(|user| {
                el("div")
                    .slot("topbar-user")
                    .child(user.to_node(self.csrf.as_deref(), "bottom"))
            }),
        ));
        let topbar = match self.topbar.take() {
            // Three columns, the outer two of equal width, so the middle is the bar's middle.
            Some(centre) => el("header")
                .slot("topbar")
                .flag("data-centred", true)
                .children((
                    el("div").slot("topbar-start").child(start),
                    el("div").slot("topbar-center").child(centre),
                    el("div").slot("topbar-end").child(end),
                )),
            None => {
                el("header")
                    .slot("topbar")
                    .children((start, el("div").slot("topbar-spacer"), end))
            }
        };
        // A page with nothing in its bar draws it on phones only, for the fold button.
        // `data-head`: the bar of a shell whose sidebar has a head (its crumbs drawn borderless).
        let topbar = topbar
            .flag("data-head", has_head)
            .flag("data-phone-only", !show_topbar);
        let had_flash = self.flash.is_some();
        let mut toaster = Toaster::new().position(shell.toasts);
        if let Some((tone, text)) = self.flash {
            toaster = toaster.toast(Toast::new(tone, text));
        }
        if let Some(token) = &self.csrf {
            toaster = toaster.csrf(token.clone());
        }
        let title = el("h1")
            .slot("page-title")
            .attr_opt("data-face", self.title_face.map(Face::id))
            .uses(if self.title_face.is_some() {
                Uses::SHELL_PARTS
            } else {
                Uses::NONE
            })
            .child(self.title.clone());
        let aside = std::mem::take(&mut self.title_aside);
        let leading = self.leading.take();
        let meta = std::mem::take(&mut self.meta);
        let has_meta = !meta.is_empty();
        // A title with a leading slot, badges beside it, a line or meta under it, or a
        // record header stands in a heading of its own.
        let title: Node = if !self.record
            && leading.is_none()
            && aside.is_empty()
            && self.subtitle.is_none()
            && !has_meta
        {
            title.into()
        } else {
            let subtitle = self
                .subtitle
                .take()
                .map(|content| el("p").slot("page-subtitle").child(content));
            let meta = has_meta.then(|| Meta::list(meta));
            // In a record header the title and the badges beside it are one row, so on a wide
            // screen the actions sit at the end of that row and the facts run under both.
            let (title, aside): (Node, Vec<Node>) = if self.record {
                (
                    el("div")
                        .slot("page-title-row")
                        .children((title, aside))
                        .into(),
                    Vec::new(),
                )
            } else {
                (title.into(), aside)
            };
            let heading = el("div").slot("page-heading").uses(Uses::SHELL_PARTS);
            match leading {
                Some(lead) => heading
                    .children((
                        el("div").slot("page-leading").child(lead),
                        el("div")
                            .slot("page-heading-body")
                            .children((title, aside, subtitle, meta)),
                    ))
                    .into(),
                None => heading.children((title, aside, subtitle, meta)).into(),
            }
        };
        let heading = el("div")
            .slot("page-header")
            .attr_opt("data-variant", self.record.then_some("record"))
            .uses(if self.record {
                Uses::SHELL_PARTS
            } else {
                Uses::NONE
            })
            .children((
                title,
                (!self.actions.is_empty()).then(|| {
                    el("div")
                        .slot("page-actions")
                        .child(std::mem::take(&mut self.actions))
                }),
                (!self.header_end.is_empty()).then(|| {
                    el("div")
                        .slot("page-header-end")
                        .uses(Uses::SHELL_PARTS)
                        .child(std::mem::take(&mut self.header_end))
                }),
                self.steps.take(),
            ));
        let main = el("main")
            .slot("page")
            .attr("id", "main")
            .attr("tabindex", -1_i64)
            .children((
                // With the links in the top bar, the trail stands over the heading.
                (header && !crumbs_empty).then_some(crumbs),
                heading,
                std::mem::take(&mut self.body),
            ));
        let subnav_path = self.path.split(['?', '#']).next().unwrap_or(&self.path);
        let subnav = self.subnav.take().map(|nav| nav.to_node(subnav_path));
        let wrapper = el("div")
            .slot("sidebar-wrapper")
            .attr_opt("data-shell-skin", self.shell.skin)
            .attr("data-ui-keep-attrs", "data-collapsed data-mobile-open")
            .attr_opt(
                "data-layout",
                (self.layout != ShellLayout::Sidebar).then_some(self.layout.id()),
            )
            .attr_opt(
                "data-collapse",
                (shell.collapse != Collapse::Icons).then_some(shell.collapse.id()),
            )
            .flag("data-collapsed", collapsed)
            .uses(Uses::SIDEBAR.with(Uses::CORE))
            .children((
                shell.sidebar(
                    &self.path,
                    self.csrf.as_deref(),
                    !header,
                    collapsed,
                    mode,
                    Slots {
                        user,
                        head,
                        header: self.header_slot.as_ref().or(shell.header_slot.as_ref()),
                        badge,
                        footer: self.footer_slot.as_ref().or(shell.footer_slot.as_ref()),
                    },
                ),
                el("div").slot("sidebar-overlay"),
                subnav,
                el("div").slot("sidebar-inset").children((topbar, main)),
            ));
        let title = shell.document_title(self.document_title.as_deref().unwrap_or(&self.title));
        let mut view = View::new(title)
            .appearance(self.appearance)
            .status(self.status)
            .body((wrapper, toaster));
        if self.fresh {
            view = view.fresh();
        }
        if let Some(density) = self.density {
            view = view.density(density);
        }
        for theme in &self.sheets {
            view = view.theme_sheet(theme);
        }
        for font in &self.app_fonts {
            view = view.font(font);
        }
        for sheet in &self.app_sheets {
            view = view.stylesheet(sheet);
        }
        if let Some(token) = &self.csrf {
            view = view.csrf(token.clone());
        }
        if had_flash
            && let Ok(clear) = HeaderValue::from_str(&format!(
                "{FLASH_COOKIE}=; Path=/; Max-Age=0; SameSite=Lax; HttpOnly"
            ))
        {
            view = view.cookie(clear);
        }
        view
    }
}

impl IntoResponse for AppPage {
    fn into_response(self) -> Response {
        self.to_view().into_response()
    }
}

/// The app's [`Shell`], applied to this request: which link is active, whether
/// the sidebar is collapsed, a toast left for this page.
///
/// ```ignore
/// async fn show(shell: AppShell) -> AppPage {
///     shell.page("Deals").body(Button::primary("New deal").href("/deals/new"))
/// }
/// ```
#[derive(Clone, Debug)]
pub struct AppShell {
    shell: Arc<Shell>,
    path: String,
    query: Option<String>,
    collapsed: bool,
    flash: Option<(ToastTone, String)>,
    csrf: Option<String>,
    cookie: ThemeSetting,
    url: ThemeSetting,
    workspace: ThemeSetting,
    user_theme: Option<ThemeSetting>,
    user_menu: Option<UserMenu>,
    head: Option<Node>,
    header_slot: Option<Node>,
    /// The links other modules add that this request's reader may open, drawn after the
    /// shell's own groups.
    links: Vec<NavGroup>,
    /// The line below the app's name for this request, in place of the shell's.
    context: Option<Cow<'static, str>>,
    /// The badge at the end of the brand row for this request, in place of the shell's.
    badge: Option<Node>,
    footer_slot: Option<Node>,
}

impl AppShell {
    /// A page titled `title`.
    pub fn page(&self, title: impl Into<Cow<'static, str>>) -> AppPage {
        let mut page = AppPage::new(
            self.drawn_shell(),
            title.into(),
            self.path.clone(),
            self.collapsed,
            self.flash.clone(),
            self.csrf.clone(),
        )
        .appearance(self.appearance());
        page.back = Some(match self.query.as_deref().map(without_appearance) {
            Some(query) if !query.is_empty() => format!("{}?{query}", self.path),
            _ => self.path.clone(),
        });
        page.theme_locked = self.workspace.locked;
        page.user = self.user_menu.clone();
        page.head = self.head.clone();
        page.header_slot = self.header_slot.clone();
        page.badge = self.badge.clone();
        page.footer_slot = self.footer_slot.clone();
        page
    }

    /// Sets what the workspace chose, from the app's store: it lies over the
    /// app's default, and when locked the reader can't change its theme.
    #[must_use]
    pub fn workspace(mut self, setting: ThemeSetting) -> Self {
        self.workspace = setting;
        self
    }

    /// Sets what the reader chose, from the app's store, in place of the cookie.
    /// A theme set here is the app's word: it needn't be one the shell offers.
    #[must_use]
    pub fn user_theme(mut self, setting: ThemeSetting) -> Self {
        self.user_theme = Some(setting);
        self
    }

    /// Sets the user at the foot of the sidebar for this request, in place of the
    /// shell's: the person signed in, with what they may do. The app's one shell
    /// stays as it is.
    ///
    /// ```
    /// use http::HeaderMap;
    /// use navree_ui::{Shell, UserMenu};
    ///
    /// let shell = Shell::new("Agra").for_request("/", &HeaderMap::new());
    /// let html = shell
    ///     .user_menu(UserMenu::new("Priya Sharma", "priya@agra.in").action("Sign out", "/sign-out"))
    ///     .page("Home")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains("Priya Sharma"));
    /// ```
    #[must_use]
    pub fn user_menu(mut self, menu: UserMenu) -> Self {
        self.user_menu = Some(menu);
        self
    }

    /// Sets the line below the app's name for this request (a workspace, a plan), in place
    /// of the shell's [`context`](Shell::context). The app's one shell stays as it is.
    ///
    /// ```
    /// use http::HeaderMap;
    /// use navree_ui::Shell;
    ///
    /// let html = Shell::new("Agra")
    ///     .context("Customer desk")
    ///     .for_request("/", &HeaderMap::new())
    ///     .context("Ludhiana office")
    ///     .page("Home")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains("Ludhiana office") && !html.contains("Customer desk"));
    /// ```
    #[must_use]
    pub fn context(mut self, context: impl Into<Cow<'static, str>>) -> AppShell {
        self.context = Some(context.into());
        self
    }

    /// The shell this request's pages are drawn in: the app's own, or, when the request has
    /// links of other modules or a line of its own below the app's name, a copy with the
    /// links after its groups and the request's line in place of the shell's.
    fn drawn_shell(&self) -> Arc<Shell> {
        if self.links.is_empty() && self.context.is_none() {
            return self.shell.clone();
        }
        let mut shell = Shell::clone(&self.shell);
        shell.groups.extend(self.links.iter().cloned());
        if let Some(context) = &self.context {
            shell.context = Some(context.clone());
        }
        Arc::new(shell)
    }

    /// Puts `node` in the sidebar's head for this request, in place of the shell's
    /// [`head`](Shell::head) and of the brand row: the current workspace's title.
    ///
    /// ```
    /// use http::HeaderMap;
    /// use navree_ui::Shell;
    ///
    /// let html = Shell::new("Northwind")
    ///     .for_request("/orders", &HeaderMap::new())
    ///     .head("Northwind West")
    ///     .page("Orders")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"data-slot="sidebar-head""#));
    /// assert!(html.contains("Northwind West"));
    /// ```
    #[must_use]
    pub fn head(mut self, node: impl Into<Node>) -> Self {
        self.head = Some(node.into());
        self
    }

    /// Puts `slot` in the sidebar's header for this request, in place of the shell's
    /// [`header_slot`](Shell::header_slot): the switcher of the workspace this request
    /// is in.
    #[must_use]
    pub fn header_slot(mut self, slot: impl Into<Node>) -> Self {
        self.header_slot = Some(slot.into());
        self
    }

    /// Puts `slot` in the sidebar's foot for this request, above the person, in place of the
    /// shell's [`footer_slot`](Shell::footer_slot): the seats of the plan signed in to.
    ///
    /// ```
    /// use http::HeaderMap;
    /// use navree_ui::{Shell, Stat, UserMenu};
    ///
    /// let html = Shell::new("Agra")
    ///     .for_request("/", &HeaderMap::new())
    ///     .user_menu(UserMenu::new("Priya Sharma", "priya@agra.in"))
    ///     .footer_slot(Stat::new("Seats", "12 of 20"))
    ///     .page("Home")
    ///     .to_view()
    ///     .to_html();
    /// let slot = html.find("sidebar-footer-slot").unwrap();
    /// assert!(slot < html.find(r#"data-slot="sidebar-user""#).unwrap());
    /// ```
    #[must_use]
    pub fn footer_slot(mut self, slot: impl Into<Node>) -> Self {
        self.footer_slot = Some(slot.into());
        self
    }

    /// Puts `badge` at the end of the brand row for this request, in place of the shell's
    /// [`badge`](Shell::badge) and of its context line: "Internal" on the pages of a staff
    /// area.
    ///
    /// ```
    /// use http::HeaderMap;
    /// use navree_ui::{Badge, BadgeVariant, Shell};
    ///
    /// let html = Shell::new("Agra")
    ///     .context("Sales")
    ///     .for_request("/", &HeaderMap::new())
    ///     .badge(Badge::new("Internal").variant(BadgeVariant::Solid))
    ///     .page("Home")
    ///     .to_view()
    ///     .to_html();
    /// assert!(html.contains(r#"<span data-slot="badge" data-variant="solid">Internal</span></a>"#));
    /// assert!(!html.contains("sidebar-brand-context"));
    /// ```
    #[must_use]
    pub fn badge(mut self, badge: Badge) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Sets the session's CSRF token, which the shell's own forms (the user menu's
    /// actions, the theme menu) carry with JavaScript off, in place of the token the
    /// request's cookie holds: for a module that reads it from the session.
    #[must_use]
    pub fn csrf(mut self, token: impl Into<String>) -> Self {
        self.csrf = Some(token.into());
        self
    }

    /// How this request's pages look: the app's default, then the workspace's,
    /// then the reader's (the app's store, else the cookie), then `?theme=` and
    /// `?mode=`. A locked workspace keeps its theme; the mode is still the reader's.
    pub fn appearance(&self) -> Appearance {
        let mut appearance = self.shell.appearance.clone();
        self.workspace.over(&mut appearance, false);
        let locked = self.workspace.locked;
        self.user_theme
            .as_ref()
            .unwrap_or(&self.cookie)
            .over(&mut appearance, locked);
        self.url.over(&mut appearance, locked);
        appearance
    }
}

/// `query` without `theme` and `mode`, however spelt: the theme menu comes back
/// to this address, which would otherwise undo the choice just made.
fn without_appearance(query: &str) -> String {
    query
        .split('&')
        .filter(|pair| {
            let key = pair.split_once('=').map_or(*pair, |(key, _)| key);
            let key = urlencoded::parse(format!("{key}=").as_bytes())
                .next()
                .map(|(key, _)| key.into_owned())
                .unwrap_or_default();
            !pair.is_empty() && key != "theme" && key != "mode"
        })
        .collect::<Vec<_>>()
        .join("&")
}

impl AppShell {
    /// `shell` applied to a request with these headers, at `path`.
    fn read(shell: Arc<Shell>, path: String, query: Option<String>, headers: &HeaderMap) -> Self {
        let mut collapsed = false;
        let mut flash = None;
        let mut csrf = None;
        // A page fetched ahead of a click may never be seen: its toast stays for the next.
        let prefetch = crate::op::is_prefetch(headers);
        for value in headers
            .get_all(COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
        {
            for pair in value.split(';') {
                match pair.trim().split_once('=') {
                    Some((SIDEBAR_COOKIE, "collapsed")) => collapsed = true,
                    Some((FLASH_COOKIE, text)) if !prefetch => flash = read_flash(text),
                    Some((CSRF_COOKIE, token)) => {
                        csrf = urlencoded::parse(format!("x={token}").as_bytes())
                            .next()
                            .map(|(_, token)| token.into_owned())
                    }
                    _ => {}
                }
            }
        }
        let (cookie, url) = crate::theme::read_setting(headers, query.as_deref());
        let (cookie, url) = (shell.offered(cookie), shell.offered(url));
        Self {
            shell,
            path,
            query,
            collapsed,
            flash,
            csrf,
            cookie,
            url,
            workspace: ThemeSetting::none(),
            user_theme: None,
            user_menu: None,
            head: None,
            header_slot: None,
            links: Vec::new(),
            context: None,
            badge: None,
            footer_slot: None,
        }
    }

    /// This shell with the links other modules add that the reader of the request of `parts`
    /// may open, for a shell that asks for them ([`Shell::contributed`]): decided on the
    /// server for this request. The extractor and the native shell document both take their
    /// links from here, so a page and the document it stands in list the same links.
    pub(crate) async fn with_contributed(mut self, parts: &mut Parts) -> AppShell {
        if self.shell.contributed {
            self.links = links::drawn(parts).await;
        }
        self
    }
}

impl FromRequestParts for AppShell {
    type Rejection = <Scoped<Shell> as FromRequestParts>::Rejection;

    async fn from_request_parts(parts: &mut Parts) -> Result<Self, Self::Rejection> {
        let Scoped(shell) = Scoped::<Shell>::from_request_parts(parts).await?;
        let applied = Self::read(
            shell,
            parts.uri.path().to_owned(),
            parts.uri.query().map(str::to_owned),
            &parts.headers,
        );
        // The links other modules add, those this request's reader may open: decided on the
        // server for this request, only for a shell that asks for them.
        Ok(applied.with_contributed(parts).await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render;

    fn shell() -> Shell {
        Shell::new("Agra")
            .group(NavGroup::plain().item(NavItem::new("Home", "/").icon(icons::HOUSE)))
            .group(
                NavGroup::new("Sales")
                    .item(
                        NavItem::new("Deals", "/deals")
                            .icon(icons::HANDSHAKE)
                            .count("12")
                            .sub(NavItem::new("Won", "/deals/won")),
                    )
                    .item(NavItem::new("Contacts", "/contacts").icon(icons::USERS)),
            )
    }

    #[test]
    fn the_longest_match_is_the_active_link() {
        let html = shell().page("x", "/deals/won").to_view().to_html();
        assert_eq!(
            html.matches("aria-current=\"page\"").count(),
            2,
            "the sub-item and the breadcrumb: {html}"
        );
        assert!(html.contains(r#"<a data-slot="sidebar-sub-item" href="/deals/won" title="Won" aria-current="page">"#), "{html}");
        let html = shell().page("x", "/deals/12").to_view().to_html();
        assert!(
            html.contains(r#"href="/deals" title="Deals" aria-current="page""#),
            "{html}"
        );
        let html = shell().page("x", "/").to_view().to_html();
        assert!(
            html.contains(r#"href="/" title="Home" aria-current="page""#),
            "{html}"
        );
    }

    #[test]
    fn a_live_group_is_a_region_its_stream_refreshes() {
        let live = Shell::new("Agra").group(
            NavGroup::new("Inbox")
                .item(NavItem::new("Open", "/inbox").count("12"))
                .live(
                    "views",
                    "/inbox/fragments/views",
                    "/inbox/events",
                    Some("conversations"),
                ),
        );
        let view = live.page("x", "/inbox").to_view();
        let html = view.to_html();
        assert!(html.contains(r#"<div data-slot="sidebar-group" id="views" data-ui-region data-ui-src="/inbox/fragments/views" data-ui-live-src="/inbox/events" data-ui-live-event="conversations">"#), "{html}");
        assert!(view.uses().has(Uses::LIVE));
        // A name an event can't have is left out: the group follows every event.
        let html = Shell::new("Agra")
            .group(NavGroup::plain().live("v", "/v", "/e", Some("open")))
            .page("x", "/")
            .to_view()
            .to_html();
        assert!(!html.contains("data-ui-live-event"), "{html}");
        assert!(
            !shell()
                .page("x", "/")
                .to_view()
                .to_html()
                .contains("data-ui-region")
        );
    }

    #[test]
    fn the_home_link_only_matches_itself() {
        let html = shell().page("x", "/contacts").to_view().to_html();
        assert!(
            !html.contains(r#"href="/" title="Home" aria-current"#),
            "{html}"
        );
    }

    #[test]
    fn a_shell_page_loads_what_it_uses() {
        let view = shell().page("x", "/").to_view();
        assert!(view.uses().has(Uses::CORE));
        assert!(view.uses().has(Uses::SIDEBAR));
        assert!(
            !view.uses().has(Uses::OVERLAY),
            "no menu, no overlay module"
        );
    }

    #[test]
    fn flash_cookies_round_trip() {
        let cookie = flash_cookie_toned(ToastTone::Success, "Deal \"Agra\" created; ok").unwrap();
        let text = cookie.to_str().unwrap();
        assert!(
            !text.split(';').next().unwrap()[FLASH_COOKIE.len() + 1..].contains([' ', '"']),
            "{text}"
        );
        let value = text.split(';').next().unwrap().split_once('=').unwrap().1;
        let input = format!("x={value}");
        let (_, decoded) = urlencoded::parse(input.as_bytes()).next().unwrap();
        assert_eq!(decoded, "Deal \"Agra\" created; ok");
    }

    #[test]
    fn a_flash_reads_back_with_its_tone() {
        assert_eq!(
            read_flash("Done"),
            Some((ToastTone::Success, "Done".to_owned()))
        );
        assert_eq!(
            read_flash("danger:Payment%20failed"),
            Some((ToastTone::Danger, "Payment failed".to_owned()))
        );
        assert_eq!(
            read_flash("warning:a%3Ab"),
            Some((ToastTone::Warning, "a:b".to_owned()))
        );
        assert_eq!(
            read_flash("info:x"),
            Some((ToastTone::Info, "x".to_owned()))
        );
        assert_eq!(
            read_flash("forged:x"),
            Some((ToastTone::Success, "forged:x".to_owned())),
            "any other value is just text"
        );
    }

    #[test]
    fn a_page_shows_a_danger_flash_as_danger_and_clears_it() {
        let shell = Arc::new(shell());
        let page = AppPage::new(
            shell,
            "x".into(),
            "/".to_owned(),
            false,
            read_flash("danger:Payment%20failed"),
            None,
        );
        let view = page.to_view();
        let html = view.to_html();
        assert!(html.contains(r#"data-tone="danger""#), "{html}");
        assert!(html.contains("Payment failed"), "{html}");
        let response = view.into_response();
        assert!(
            response.headers()["set-cookie"]
                .to_str()
                .unwrap()
                .contains("Max-Age=0")
        );
    }

    #[test]
    fn every_page_has_the_toaster_and_a_flash_is_a_toast_in_it() {
        let html = shell().page("x", "/").to_view().to_html();
        assert!(
            html.contains(
                r#"<section data-slot="toaster" id="ui-toaster" aria-label="Notifications""#
            ),
            "{html}"
        );
        assert!(!html.contains(r#"data-slot="toast""#), "{html}");
        let flash = AppPage::new(
            Arc::new(shell()),
            "x".into(),
            "/".to_owned(),
            false,
            read_flash("warning:Almost%20full"),
            None,
        )
        .to_view()
        .to_html();
        let toaster = flash.split(r#"data-slot="toaster""#).nth(1).unwrap();
        assert!(toaster.contains(r#"data-tone="warning""#), "{flash}");
        assert!(toaster.contains(r#"role="status""#), "{flash}");
        assert!(toaster.contains("Almost full"), "{flash}");
        // It stands after the page, so it is the last thing a keyboard reaches.
        assert!(
            flash.find("sidebar-wrapper").unwrap() < flash.find(r#"data-slot="toaster""#).unwrap()
        );
        assert!(
            flash.trim_end().ends_with("</section></body></html>"),
            "{flash}"
        );
    }

    #[test]
    fn a_menus_post_items_post_through_the_one_post_form_with_the_token() {
        use crate::components::{DropdownMenu, MenuItem};
        let menu = || {
            DropdownMenu::new("m", "Actions")
                .item(MenuItem::post("Archive", "/a"))
                .item(MenuItem::post("Delete", "/d"))
        };
        let page = |csrf: Option<&str>, body: crate::node::Node| {
            AppPage::new(
                Arc::new(shell()),
                "x".into(),
                "/".to_owned(),
                false,
                None,
                csrf.map(str::to_owned),
            )
            .body(body)
            .to_view()
            .to_html()
        };
        // Inside a form of the page, as the docs invite: the items still belong to the post form.
        let form = el("form").attr("action", "/save").child(menu());
        let html = page(Some("tok"), form.into());
        assert_eq!(html.matches(r#"<form id="ui-post""#).count(), 1, "{html}");
        assert!(
            html.contains(r#"<form id="ui-post" method="post" novalidate hidden data-ui-form><input type="hidden" name="_csrf" value="tok"></form>"#),
            "{html}"
        );
        // After everything else, outside every form of the page.
        let post_form = html.find(r#"<form id="ui-post""#).unwrap();
        assert!(html.find("</form>").unwrap() < post_form, "{html}");
        // No post item, no post form.
        let plain = page(Some("tok"), el("p").child("hi").into());
        assert!(!plain.contains("ui-post"), "{plain}");
    }

    #[test]
    fn an_item_can_say_whether_it_is_the_current_page() {
        // Three links to one path that differ only in their query: the path can't tell them apart.
        let shell = Shell::new("Agra").group(
            NavGroup::plain()
                .item(NavItem::new("All", "/log").icon(icons::LIST).current(false))
                .item(
                    NavItem::new("Queries", "/log?type=query")
                        .icon(icons::DATABASE)
                        .current(true),
                )
                .item(
                    NavItem::new("Mail", "/log?type=mail")
                        .icon(icons::MAIL)
                        .current(false),
                ),
        );
        let html = shell.page("x", "/log").to_view().to_html();
        assert!(
            html.contains(r#"href="/log?type=query" title="Queries" aria-current="page""#),
            "{html}"
        );
        assert_eq!(
            html.matches("data-slot=\"sidebar-item\"").count(),
            3,
            "{html}"
        );
        assert_eq!(
            html.matches("aria-current=\"page\"").count(),
            2,
            "the item and the breadcrumb: {html}"
        );
    }

    #[test]
    fn a_shell_applies_to_a_request_it_did_not_come_from() {
        use http::header::{COOKIE, HeaderMap, HeaderValue};
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_static("navree_ui_sidebar=collapsed; navree_ui_flash=Saved"),
        );
        let html = shell()
            .for_request("/deals", &headers)
            .page("Deals")
            .to_view()
            .to_html();
        assert!(
            html.contains(r#"data-mobile-open" data-collapsed>"#),
            "{html}"
        );
        assert!(
            html.contains("Saved"),
            "the toast the last page left: {html}"
        );
        assert!(
            html.contains(r#"href="/deals" title="Deals" aria-current="page""#),
            "{html}"
        );
        // A page fetched ahead of a click leaves the toast for the one that is seen.
        headers.insert("x-navree-prefetch", HeaderValue::from_static("1"));
        let html = shell()
            .for_request("/deals", &headers)
            .page("Deals")
            .to_view()
            .to_html();
        assert!(!html.contains("Saved"), "{html}");
        // No cookies, an expanded sidebar.
        let html = shell()
            .for_request("/deals", &HeaderMap::new())
            .page("Deals")
            .to_view()
            .to_html();
        assert!(
            !html.contains(r#"data-mobile-open" data-collapsed>"#),
            "{html}"
        );
    }

    #[test]
    fn a_request_can_have_its_own_user_menu_header_slot_and_token() {
        use http::header::HeaderMap;
        let app = shell()
            .user(UserMenu::new("Shell user", "shell@agra.in"))
            .header_slot(el("span").child("Every workspace"));
        // The app's one shell, as it is.
        let html = app
            .for_request("/deals", &HeaderMap::new())
            .page("Deals")
            .to_view()
            .to_html();
        assert!(html.contains("Shell user"), "{html}");
        assert!(
            html.contains(
                r#"<div data-slot="sidebar-header-slot"><span>Every workspace</span></div>"#
            ),
            "{html}"
        );
        // This request's.
        let html = app
            .for_request("/deals", &HeaderMap::new())
            .user_menu(
                UserMenu::new("Priya Sharma", "priya@agra.in").action("Sign out", "/sign-out"),
            )
            .header_slot(el("span").child("Ludhiana desk"))
            .csrf("tok")
            .page("Deals")
            .to_view()
            .to_html();
        assert!(
            html.contains("Priya Sharma") && !html.contains("Shell user"),
            "{html}"
        );
        assert!(
            html.contains("Ludhiana desk") && !html.contains("Every workspace"),
            "{html}"
        );
        assert!(
            html.contains(r#"<form method="post" action="/sign-out" data-ui-form><input type="hidden" name="_csrf" value="tok">"#),
            "the token goes with the user menu's action: {html}"
        );
        // A shell with no slot draws no box for one.
        let plain = shell().page("x", "/").to_view().to_html();
        assert!(!plain.contains("sidebar-header-slot"), "{plain}");
    }

    #[test]
    fn the_app_can_draw_its_own_mark() {
        let html = shell()
            .logo("/brand/agra.svg")
            .page("x", "/")
            .to_view()
            .to_html();
        assert!(
            html.contains(
                r#"<span data-slot="sidebar-logo"><img src="/brand/agra.svg" alt=""></span>"#
            ),
            "{html}"
        );
        assert!(
            !shell()
                .logo("javascript:alert(1)")
                .page("x", "/")
                .to_view()
                .to_html()
                .contains("javascript")
        );
    }

    #[test]
    fn a_lazy_group_is_fetched_once_and_answered_by_its_own_drawing() {
        let shell = |count: Option<&'static str>| {
            let mut deals = NavItem::new("Deals", "/deals").icon(icons::HANDSHAKE);
            if let Some(count) = count {
                deals = deals.count(count);
            }
            Shell::new("Agra").group(NavGroup::new("Sales").item(deals).lazy("menu", "/menu"))
        };
        let view = shell(None).page("Deals", "/deals/7").to_view();
        let html = view.to_html();
        assert!(
            html.contains(r#"<div data-slot="sidebar-group" id="menu" data-ui-region data-ui-src="/menu" data-ui-lazy>"#),
            "{html}"
        );
        assert!(!view.uses().has(Uses::LIVE), "a lazy group needs no stream");
        let answer = render(
            &shell(Some("1,000+"))
                .live_group("menu", "/deals/7")
                .unwrap(),
        );
        assert!(
            answer.starts_with(r#"<div data-slot="sidebar-group" id="menu""#),
            "{answer}"
        );
        assert!(
            answer.contains(r#"aria-current="page""#),
            "the link stays marked: {answer}"
        );
        assert!(answer.contains("1,000+"), "{answer}");
        assert!(shell(None).live_group("other", "/").is_none());
    }

    #[test]
    fn a_group_whose_source_is_refused_is_drawn_as_it_is_and_never_fetched() {
        for src in [
            "https://other.example/menu",
            "//other.example/menu",
            "javascript:x",
            "#",
        ] {
            let html = Shell::new("Agra")
                .group(
                    NavGroup::new("Sales")
                        .item(NavItem::new("Deals", "/deals"))
                        .lazy("menu", src),
                )
                .group(
                    NavGroup::new("Inbox")
                        .item(NavItem::new("Open", "/inbox"))
                        .live("views", src, "/events", Some("views")),
                )
                .page("Deals", "/deals")
                .to_view()
                .to_html();
            assert!(
                html.contains(r#"<div data-slot="sidebar-group" id="menu">"#),
                "{src}: {html}"
            );
            assert!(
                html.contains(r#"<div data-slot="sidebar-group" id="views">"#),
                "{src}: {html}"
            );
            for name in [
                "data-ui-region",
                "data-ui-src",
                "data-ui-lazy",
                "data-ui-live-src",
            ] {
                assert!(!html.contains(name), "{src}: {name} in {html}");
            }
        }
    }

    #[test]
    fn there_is_no_shape_for_initials_in_an_avatar() {
        let html = render(&Avatar::placeholder("Anu").into());
        assert!(!html.contains(">A<"));
        assert!(html.contains("<svg"));
    }

    #[test]
    fn contributed_draws_nothing_without_a_request() {
        use http::header::HeaderMap;
        assert_eq!(
            shell()
                .contributed()
                .page("Deals", "/deals")
                .to_view()
                .to_html(),
            shell().page("Deals", "/deals").to_view().to_html()
        );
        let applied = |shell: Shell| {
            shell
                .for_request("/deals", &HeaderMap::new())
                .page("Deals")
                .to_view()
                .to_html()
        };
        assert_eq!(applied(shell().contributed()), applied(shell()));
    }

    #[test]
    fn app_shell_context_replaces_the_shells_line_for_one_request() {
        use http::header::HeaderMap;
        let shell = Shell::new("Agra").context("Customer desk");
        let html = shell
            .for_request("/", &HeaderMap::new())
            .context("Ludhiana office")
            .page("Home")
            .to_view()
            .to_html();
        assert!(
            html.contains("Ludhiana office") && !html.contains("Customer desk"),
            "{html}"
        );
        // The app's one shell is as it was.
        let html = shell
            .for_request("/", &HeaderMap::new())
            .page("Home")
            .to_view()
            .to_html();
        assert!(
            html.contains("Customer desk") && !html.contains("Ludhiana office"),
            "{html}"
        );
        // The document a native client draws its chrome from has the request's line too.
        #[cfg(feature = "native-preview")]
        {
            let parts = NativeShellParts::default();
            let document = shell
                .for_request("/", &HeaderMap::new())
                .context("Ludhiana office")
                .native_document(None, &parts);
            assert_eq!(document.context, Some("Ludhiana office".to_owned()));
            let document = shell
                .for_request("/", &HeaderMap::new())
                .native_document(None, &parts);
            assert_eq!(document.context, Some("Customer desk".to_owned()));
        }
    }

    #[test]
    fn shell_groups_adds_multiple_nav_groups_in_order() {
        let grouped = Shell::new("Agra").groups([
            NavGroup::new("Sales").item(NavItem::new("Deals", "/deals")),
            NavGroup::new("System").item(NavItem::new("Settings", "/settings")),
        ]);
        let one_by_one = Shell::new("Agra")
            .group(NavGroup::new("Sales").item(NavItem::new("Deals", "/deals")))
            .group(NavGroup::new("System").item(NavItem::new("Settings", "/settings")));
        assert_eq!(
            grouped.page("Deals", "/deals").to_view().to_html(),
            one_by_one.page("Deals", "/deals").to_view().to_html()
        );
    }

    #[test]
    fn record_header_leading_and_meta_render_valid_markup() {
        let view = Shell::new("Agra")
            .page("Ananya Sharma", "/contacts/1")
            .record()
            .leading(Avatar::initials("Ananya Sharma"))
            .title_aside(Badge::new("Active"))
            .subtitle("Acme Logistics")
            .meta([
                Meta::icon(icons::MAIL, "ananya@acme.test"),
                Meta::new("Mumbai"),
            ])
            .actions(Button::outline("Edit").href("/contacts/1/edit"))
            .to_view();
        let html = view.to_html();
        assert!(view.uses().has(Uses::SHELL_PARTS));
        assert!(
            html.contains(r#"<div data-slot="page-header" data-variant="record">"#),
            "{html}"
        );
        let lead_at = html.find(r#"<div data-slot="page-leading">"#).unwrap();
        let title_at = html
            .find(r#"<h1 data-slot="page-title">Ananya Sharma</h1>"#)
            .unwrap();
        let sub_at = html
            .find(r#"<p data-slot="page-subtitle">Acme Logistics</p>"#)
            .unwrap();
        let meta_at = html.find(r#"<ul data-slot="meta">"#).unwrap();
        assert!(lead_at < title_at && title_at < sub_at && sub_at < meta_at);
        // Never a <ul> inside the subtitle's <p>.
        assert!(html[sub_at..meta_at].contains("</p>"), "{html}");
    }
}
