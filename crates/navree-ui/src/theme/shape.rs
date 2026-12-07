//! What a theme says beyond its [`ThemeSpec`](super::ThemeSpec): a [`Shape`].
//!
//! A spec is a struct apps build literally, so it can't gain a field in 1.x. A shape is a
//! value of its own that a theme of your own carries beside its spec
//! ([`Theme::with_shape`](super::Theme::with_shape)): the corners of each kind of part
//! ([`Corners`]), the type scale ([`TypeScale`]), the sizes of controls, the shell and the
//! page ([`Sizes`]), how raised parts stand off the page ([`Elevation`] and [`Shadows`]),
//! and discrete style choices ([`Looks`]). Each value is a CSS custom property that
//! the stylesheet reads with today's value as its fallback
//! (`var(--radius-button,var(--radius))`), and a theme's stylesheet writes it only when the
//! shape sets it. So a theme with the default shape, and every
//! built-in theme, writes and draws exactly what it did before shapes existed: the same
//! stylesheet, the same short form and key, the same stored theme and Rust.
//!
//! Every value is typed and bounded, and checked when the theme takes it: nothing in a shape
//! is a CSS string.

use std::fmt::Write as _;
use std::sync::LazyLock;

use serde_json::{Map, Value};

use super::Rgb;
use super::fields::{Entry, ThemeFieldGroup, ThemeFieldKind};

/// A corner: a length, or round ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Corner {
    /// `n` px, from 0 to 32.
    Px(u8),
    /// Round ends whatever the part's height: a pill, or a circle when the part is square.
    /// Written as `999px`.
    Pill,
}

/// The value a pill is kept and written as, in px.
const PILL: i32 = 999;

/// The largest corner in px, short of a pill.
const MOST_CORNER: i32 = 32;

impl Corner {
    /// The value a slot keeps.
    const fn value(self) -> i32 {
        match self {
            Self::Px(n) => n as i32,
            Self::Pill => PILL,
        }
    }

    /// The corner a slot's value is.
    fn of(value: i32) -> Self {
        if value == PILL {
            Self::Pill
        } else {
            Self::Px(u8::try_from(value).unwrap_or(u8::MAX))
        }
    }
}

/// How many kinds of part take a corner of their own.
const PARTS: usize = 20;

/// The corners of each kind of part. A part you don't set keeps the theme's
/// [`Radius`](super::Radius): its control corner for controls and rows, its surface corner
/// for surfaces. A checkbox keeps the control corner always: a round box reads as a radio.
///
/// ```
/// use navree_ui::theme::{Corner, Corners};
///
/// let corners = Corners::new()
///     .button(Corner::Pill)
///     .badge(Corner::Pill)
///     .field(Corner::Px(10))
///     .card(Corner::Px(16));
/// assert!(!corners.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Corners([Option<Corner>; PARTS]);

impl Corners {
    /// No corner of its own for any part.
    pub const fn new() -> Self {
        Self([None; PARTS])
    }

    const fn with(mut self, at: usize, corner: Corner) -> Self {
        self.0[at] = Some(corner);
        self
    }

    /// Buttons, and the outer corners of a button group.
    pub const fn button(self, corner: Corner) -> Self {
        self.with(0, corner)
    }

    /// Badges, and the count on a tab.
    pub const fn badge(self, corner: Corner) -> Self {
        self.with(1, corner)
    }

    /// Toggles, the items of a toggle group, segmented tabs and their track, and the
    /// switch, whose thumb follows it.
    pub const fn toggle(self, corner: Corner) -> Self {
        self.with(2, corner)
    }

    /// Avatars.
    pub const fn avatar(self, corner: Corner) -> Self {
        self.with(3, corner)
    }

    /// Inputs, text areas, native selects, input groups, the select and combobox controls
    /// and the phone input.
    pub const fn field(self, corner: Corner) -> Self {
        self.with(4, corner)
    }

    /// The sidebar's items, its brand and user rows, the top bar's links, and the rows of
    /// menus and popovers.
    pub const fn nav(self, corner: Corner) -> Self {
        self.with(5, corner)
    }

    /// Cards, stats, fact cards, items and tables.
    pub const fn card(self, corner: Corner) -> Self {
        self.with(6, corner)
    }

    /// Alerts, a tab's alert and code blocks.
    pub const fn panel(self, corner: Corner) -> Self {
        self.with(7, corner)
    }

    /// Popovers, hover cards, menus, the select's list, dialogs and drawers.
    pub const fn overlay(self, corner: Corner) -> Self {
        self.with(8, corner)
    }

    /// A card in the sidebar's foot slot ([`Shell::footer_slot`](crate::Shell::footer_slot)).
    /// Without it, the cards' corner.
    pub const fn sidebar_card(self, corner: Corner) -> Self {
        self.with(9, corner)
    }

    /// Toasts (`--radius-toast`). Without it, `--radius-lg`.
    pub const fn toast(self, corner: Corner) -> Self {
        self.with(10, corner)
    }

    /// Filter chips (`--radius-chip`). Without it, a pill.
    pub const fn chip(self, corner: Corner) -> Self {
        self.with(11, corner)
    }

    /// A sidebar link's count when drawn as a chip (`--radius-count`). Without it, `--radius`.
    pub const fn count(self, corner: Corner) -> Self {
        self.with(12, corner)
    }

    /// The icon box of an empty or state block (`--radius-empty-media`). Without it, `--radius`.
    pub const fn empty_media(self, corner: Corner) -> Self {
        self.with(13, corner)
    }

    /// The count on a tab (`--radius-tab-count`). Without it, the badges' corner.
    pub const fn tab_count(self, corner: Corner) -> Self {
        self.with(14, corner)
    }

    /// A record's tag chips ([`TagChips`](crate::TagChips), `--radius-tag`). Without it, the
    /// badges' corner.
    pub const fn tag(self, corner: Corner) -> Self {
        self.with(15, corner)
    }

    /// An [`ActivityCard`](crate::ActivityCard) (`--radius-activity`). Without it, the card's
    /// corner.
    pub const fn activity(self, corner: Corner) -> Self {
        self.with(16, corner)
    }

    /// The tinted and boxed blocks inside an activity card: a quote, a recording, file rows
    /// (`--radius-activity-inset`). Without it, `--radius`.
    pub const fn activity_inset(self, corner: Corner) -> Self {
        self.with(17, corner)
    }

    /// A [`Composer`](crate::Composer)'s frame (`--radius-composer`). Without it, the card's
    /// corner.
    pub const fn composer(self, corner: Corner) -> Self {
        self.with(18, corner)
    }

    /// A record page's header and the strip of steps at its foot, whose bottom corners follow
    /// it (`--radius-record`). Without it, the card's corner.
    pub const fn record(self, corner: Corner) -> Self {
        self.with(19, corner)
    }

    /// The longest short-form segment this group can write.
    pub(crate) const FORM_MOST: usize = 2 + PARTS * (1 + Kind::Corner.width());

    /// Whether no part has a corner of its own.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// A face: one of a page's three families. The text face is the theme's [`Font`](super::Font)
/// or the app's own; the display face draws headings, the page title and the brand when the
/// app gives one ([`AppFont::as_face`](crate::AppFont::as_face)), and the text face when it
/// doesn't; the mono face draws code and figures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Face {
    /// The text face: `--font-sans`.
    Text,
    /// The display face: `--font-display`, or the text face when the app has none.
    Display,
    /// The mono face: `--font-mono`.
    Mono,
}

impl Face {
    /// Every face.
    const ALL: [Self; 3] = [Self::Text, Self::Display, Self::Mono];

    /// The id a stored theme names it by, and the page title's `data-face`.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Display => "display",
            Self::Mono => "mono",
        }
    }

    /// Its letter in the short form.
    const fn letter(self) -> char {
        match self {
            Self::Text => 't',
            Self::Display => 'd',
            Self::Mono => 'm',
        }
    }

    /// The custom property that holds it, without `--`.
    pub(crate) const fn property(self) -> &'static str {
        match self {
            Self::Text => "font-sans",
            Self::Display => "font-display",
            Self::Mono => "font-mono",
        }
    }

    /// What a face of the app's own falls back to while it loads or where it lacks a glyph.
    pub(crate) const fn fallback(self) -> &'static str {
        match self {
            Self::Text | Self::Display => {
                "ui-sans-serif,system-ui,-apple-system,\"Segoe UI\",Roboto,sans-serif"
            }
            Self::Mono => "ui-monospace,SFMono-Regular,Menlo,Consolas,monospace",
        }
    }

    /// What a text step drawn in it reads.
    const fn css(self) -> &'static str {
        match self {
            Self::Text => "var(--font-sans)",
            Self::Display => "var(--font-display,var(--font-sans))",
            Self::Mono => "var(--font-mono)",
        }
    }

    const fn value(self) -> i32 {
        match self {
            Self::Text => 0,
            Self::Display => 1,
            Self::Mono => 2,
        }
    }

    fn of(value: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|face| face.value() == value)
    }
}

/// How one kind of text is set: its size in px, its line height, its weight, its tracking in
/// em and its [`Face`]. A value you don't set keeps the toolkit's.
///
/// ```
/// use navree_ui::theme::{Face, TextStyle};
///
/// let title = TextStyle::px(28).line(1.15).weight(600).tracking(-0.025).face(Face::Display);
/// let quieter = TextStyle::new().weight(500);
/// assert_ne!(title, quieter);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct TextStyle([Option<i32>; FIELDS]);

/// How many values a text style holds.
const FIELDS: usize = 5;

impl TextStyle {
    /// Nothing set: the toolkit's own.
    pub const fn new() -> Self {
        Self([None; FIELDS])
    }

    /// Text `size` px tall, from 10 to 72.
    pub const fn px(size: u16) -> Self {
        let mut style = Self::new();
        style.0[0] = Some(size as i32);
        style
    }

    /// Its line height, as a multiple of its size: from 1 to 2, to two places.
    pub fn line(mut self, line: f64) -> Self {
        let value = scaled(line, 100.0);
        self.0[1] = Some(if (100..=200).contains(&value) {
            value
        } else {
            i32::MIN
        });
        self
    }

    /// Its line height in whole pixels: from 10 to 120 px.
    pub const fn line_px(mut self, px: u16) -> Self {
        let value = px as i32;
        self.0[1] = Some(if value >= LEAST_LINE_PX && value <= MOST_LINE_PX {
            LINE_PX_OFFSET + value
        } else {
            i32::MIN
        });
        self
    }

    /// Its weight: 400, 500, 600 or 700.
    pub const fn weight(mut self, weight: u16) -> Self {
        self.0[2] = Some(weight as i32);
        self
    }

    /// Its tracking (letter spacing) in em: from -0.06 to 0.1, to three places.
    pub fn tracking(mut self, em: f64) -> Self {
        self.0[3] = Some(scaled(em, 1000.0));
        self
    }

    /// The face it is drawn in.
    pub const fn face(mut self, face: Face) -> Self {
        self.0[4] = Some(face.value());
        self
    }
}

/// `value` times `by`, to the nearest whole: what a slot keeps. Anything that isn't a number
/// is kept as a value no slot holds, so it is refused.
fn scaled(value: f64, by: f64) -> i32 {
    let scaled = (value * by).round();
    if scaled.is_finite() && scaled.abs() < 1e6 {
        scaled as i32
    } else {
        i32::MIN
    }
}

/// How many kinds of text take a style of their own.
const STEPS: usize = 73;

/// How many steps the type scale's first group of the short form holds: its keys `a` to `y` but
/// `q` are taken. The steps after them are in a group of their own, `u`, from `a` again.
const FIRST_STEPS: usize = 24;

/// Where the type scale's third group of the short form, `v`, starts: the second's keys `a` to
/// `y` are taken. Its keys start at `a` again.
const SECOND_STEPS: usize = 49;

/// Where the type scale's fourth group of the short form, `x`, starts: the activity stream's
/// steps, after the third's, and the steps added since. Its keys start at `a` again.
const ACTIVITY_STEPS_AT: usize = 57;

/// How many characters one text step's entry takes in the short form (key + 5 fields).
const STEP_FORM: usize = 1
    + Kind::Size.width()
    + Kind::Line.width()
    + Kind::Weight.width()
    + Kind::Tracking.width()
    + Kind::Face.width();

/// The type scale: a [`TextStyle`] for each kind of text the toolkit draws that a design sets
/// apart. A kind you don't set keeps the toolkit's. Sizes are pixels, so text keeps its size
/// under every density, as the toolkit's own text does.
///
/// ```
/// use navree_ui::theme::{Face, TextStyle, TypeScale};
///
/// let scale = TypeScale::new()
///     .page_title(TextStyle::px(28).line(1.15).weight(600).tracking(-0.025).face(Face::Display))
///     .card_title(TextStyle::px(15).line(1.4).tracking(-0.01))
///     .stat_value(TextStyle::px(22).weight(500).face(Face::Mono));
/// assert!(!scale.is_empty());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[must_use]
pub struct TypeScale([TextStyle; STEPS]);

// An array longer than 32 has no `Default` of its own.
impl Default for TypeScale {
    fn default() -> Self {
        Self::new()
    }
}

impl TypeScale {
    /// Every kind of text as the toolkit sets it.
    pub const fn new() -> Self {
        Self([TextStyle::new(); STEPS])
    }

    const fn with(mut self, at: usize, style: TextStyle) -> Self {
        self.0[at] = style;
        self
    }

    /// A page's title in the app shell. Without it: 20 px, 600, line 1.25, -0.01 em, in the
    /// display face.
    pub const fn page_title(self, style: TextStyle) -> Self {
        self.with(0, style)
    }

    /// A first-level [`Heading`](crate::Heading). Without it: 24 px, 600, line 1.25, -0.01 em,
    /// in the display face.
    pub const fn h1(self, style: TextStyle) -> Self {
        self.with(1, style)
    }

    /// A second-level heading. Without it: 20 px, as `h1` otherwise.
    pub const fn h2(self, style: TextStyle) -> Self {
        self.with(2, style)
    }

    /// A third-level heading. Without it: 16 px, as `h1` otherwise.
    pub const fn h3(self, style: TextStyle) -> Self {
        self.with(3, style)
    }

    /// A fourth-level heading. Without it: 14 px, as `h1` otherwise, in the text face.
    pub const fn h4(self, style: TextStyle) -> Self {
        self.with(4, style)
    }

    /// A card's title. Without it: 14 px, 600.
    pub const fn card_title(self, style: TextStyle) -> Self {
        self.with(5, style)
    }

    /// The app's name: the brand in the sidebar and a site's brand. Without it: the sidebar's
    /// 14 px, 500, and a site's 17 px, 650, -0.015 em; both in the display face.
    pub const fn brand(self, style: TextStyle) -> Self {
        self.with(6, style)
    }

    /// The page's body text. Without it: 14 px, 400, line 1.5.
    pub const fn body(self, style: TextStyle) -> Self {
        self.with(7, style)
    }

    /// A field's label. Without it: 13 px, 500, line 1.25.
    pub const fn label(self, style: TextStyle) -> Self {
        self.with(8, style)
    }

    /// A button of the default size. Without it: 14 px, 500, line 1.
    pub const fn button(self, style: TextStyle) -> Self {
        self.with(9, style)
    }

    /// A badge. Without it: 12 px, 500.
    pub const fn badge(self, style: TextStyle) -> Self {
        self.with(10, style)
    }

    /// The text in an input, a text area, a native select and the select's control. Without
    /// it: 14 px.
    pub const fn input(self, style: TextStyle) -> Self {
        self.with(11, style)
    }

    /// A breadcrumb trail: its size, line, tracking and face, and the current page's weight
    /// (the links keep the text's). Without it: 13 px.
    pub const fn breadcrumb(self, style: TextStyle) -> Self {
        self.with(12, style)
    }

    /// A stat's figure. Without it: 24 px, 600, line 1.2, with figures of one width in any
    /// face.
    pub const fn stat_value(self, style: TextStyle) -> Self {
        self.with(13, style)
    }

    /// A table's column headings. Without it: 13 px, 500 in a table, 14 px in a data table.
    pub const fn table_head(self, style: TextStyle) -> Self {
        self.with(14, style)
    }

    /// The signed-in person's name in the sidebar. Without it: 14 px, 500.
    pub const fn sidebar_user(self, style: TextStyle) -> Self {
        self.with(15, style)
    }

    /// A page's title drawn in the mono face ([`AppPage::title_face`](crate::AppPage::title_face)
    /// with [`Face::Mono`]): an id or a name that is a code. Without it: the page title's own
    /// size, weight, line height and tracking, set in mono.
    pub const fn page_title_mono(self, style: TextStyle) -> Self {
        self.with(16, style)
    }

    /// The title of an [`Item`](crate::Item): a row of a list, a card to choose. Without it: the
    /// text around it, in weight 500.
    pub const fn item_title(self, style: TextStyle) -> Self {
        self.with(17, style)
    }

    /// The description of an [`Item`](crate::Item), under its title. Without it: 13 px.
    pub const fn item_description(self, style: TextStyle) -> Self {
        self.with(18, style)
    }

    /// The figure of a [`Stat`](crate::Stat) drawn with [`hero`](crate::Stat::hero): the one figure
    /// a page leads with. Without it: 32 px, with the stat figure's own weight, line, tracking
    /// and face.
    pub const fn stat_hero(self, style: TextStyle) -> Self {
        self.with(19, style)
    }

    /// Small text: the line of help and the line of error under a field, and the trail of a
    /// [`Breadcrumb`](crate::Breadcrumb), which takes it unless the theme gives the
    /// breadcrumb a style of its own. Without it: 13 px.
    pub const fn small(self, style: TextStyle) -> Self {
        self.with(20, style)
    }

    /// Caption text, the step under small: a [`Badge`](crate::Badge), which takes it unless
    /// the theme gives the badge a style of its own. Without it: 12 px, 500 for a badge.
    pub const fn caption(self, style: TextStyle) -> Self {
        self.with(21, style)
    }

    /// The label over a group of the sidebar's links. Without it: 12 px.
    pub const fn sidebar_label(self, style: TextStyle) -> Self {
        self.with(22, style)
    }

    /// The labels of a [segmented button group](crate::ButtonGroup::segmented). Without it: the
    /// button's own text.
    pub const fn segment(self, style: TextStyle) -> Self {
        self.with(23, style)
    }

    /// The time of an event of a [plain timeline](crate::TimelineVariant::Plain), in its column.
    /// Without it: 12 px, 400, in the mono face.
    pub const fn timeline_time(self, style: TextStyle) -> Self {
        self.with(24, style)
    }

    /// The title of an event of a plain timeline. Without it: the text around it, in weight 600.
    pub const fn timeline_title(self, style: TextStyle) -> Self {
        self.with(25, style)
    }

    /// The detail under an event's title in a plain timeline. Without it: 13 px.
    pub const fn timeline_detail(self, style: TextStyle) -> Self {
        self.with(26, style)
    }

    /// The label of a [`FactCard`](crate::FactCard). Without it: 11 px, 600, with 0.06 em of
    /// tracking, in capitals.
    pub const fn fact_label(self, style: TextStyle) -> Self {
        self.with(27, style)
    }

    /// The value of a fact card. Without it: 18 px, 600, line 1.35.
    pub const fn fact_value(self, style: TextStyle) -> Self {
        self.with(28, style)
    }

    /// The detail under a fact card's value. Without it: 13 px.
    pub const fn fact_detail(self, style: TextStyle) -> Self {
        self.with(29, style)
    }

    /// The app's name in an [`AuthLayout`](crate::AuthLayout) that asks for the theme's own text
    /// ([`type_steps`](crate::AuthLayout::type_steps)). Without it: the `brand` step's.
    pub const fn auth_brand(self, style: TextStyle) -> Self {
        self.with(30, style)
    }

    /// The heading of such a page. Without it: the `page_title` step's.
    pub const fn auth_heading(self, style: TextStyle) -> Self {
        self.with(31, style)
    }

    /// The line under that heading, and a card's description there. Without it: 13 px.
    pub const fn auth_lead(self, style: TextStyle) -> Self {
        self.with(32, style)
    }

    /// The text in an input there. Without it: the `input` step's.
    pub const fn auth_input(self, style: TextStyle) -> Self {
        self.with(33, style)
    }

    /// The links under its form. Without it: the text around them.
    pub const fn auth_link(self, style: TextStyle) -> Self {
        self.with(34, style)
    }

    /// The value of a [`NumberStepper`](crate::NumberStepper), between its two buttons.
    /// Without it: 32 px, 500, in the mono face.
    pub const fn stepper_value(self, style: TextStyle) -> Self {
        self.with(35, style)
    }

    /// The title of a record page header (`--text-record-title-*`). Without it: the page title's.
    pub const fn record_title(self, style: TextStyle) -> Self {
        self.with(36, style)
    }

    /// Toned text (`--text-toned-*`). Without it: inherits (weight is read).
    pub const fn toned(self, style: TextStyle) -> Self {
        self.with(37, style)
    }

    /// The required-field marker (`--text-required-*`). Without it: inherits (weight is read).
    pub const fn required(self, style: TextStyle) -> Self {
        self.with(38, style)
    }

    /// A field's placeholder text (`--text-placeholder-*`). Without it: inherits (weight is read).
    pub const fn placeholder(self, style: TextStyle) -> Self {
        self.with(39, style)
    }

    /// The sidebar's current link (`--text-nav-current-*`). Without it: weight 500.
    pub const fn nav_current(self, style: TextStyle) -> Self {
        self.with(40, style)
    }

    /// A sidebar link's count (`--text-sidebar-count-*`). Without it: 400, 12 px, mono.
    pub const fn sidebar_count(self, style: TextStyle) -> Self {
        self.with(41, style)
    }

    /// A filter chip's label (`--text-chip-*`). Without it: 12 px, line 1.33, weight 500.
    pub const fn chip(self, style: TextStyle) -> Self {
        self.with(42, style)
    }

    /// The count inside a filter chip (`--text-chip-count-*`). Without it: weight 600.
    pub const fn chip_count(self, style: TextStyle) -> Self {
        self.with(43, style)
    }

    /// An inline link button (`--text-inline-link-*`). Without it: inherits.
    pub const fn inline_link(self, style: TextStyle) -> Self {
        self.with(44, style)
    }

    /// A toast's action (`--text-toast-action-*`). Without it: inherits when drawn as a link,
    /// 13 px, 500, line 1 as a button.
    pub const fn toast_action(self, style: TextStyle) -> Self {
        self.with(45, style)
    }

    /// A stacked key-value list's key (`--text-detail-key-*`). Without it: the caption step's.
    pub const fn detail_key(self, style: TextStyle) -> Self {
        self.with(46, style)
    }

    /// A stacked key-value list's value (`--text-detail-value-*`). Without it: 14 px, line 20 px,
    /// weight 500.
    pub const fn detail_value(self, style: TextStyle) -> Self {
        self.with(47, style)
    }

    /// Input text on phones (`--text-touch-input-*`). Without it: 16 px.
    pub const fn touch_input(self, style: TextStyle) -> Self {
        self.with(48, style)
    }

    /// A tab's label (`--text-tab-*`). Without it: 14 px, line 1, weight 500.
    pub const fn tab(self, style: TextStyle) -> Self {
        self.with(49, style)
    }

    /// The open tab's label (`--text-tab-current-*`): only its weight is read, the rest being a
    /// tab's. Without it: a tab's weight.
    pub const fn tab_current(self, style: TextStyle) -> Self {
        self.with(50, style)
    }

    /// The count on a tab (`--text-tab-count-*`). Without it: 12 px, weight 500.
    pub const fn tab_count(self, style: TextStyle) -> Self {
        self.with(51, style)
    }

    /// A record header's facts (`--text-record-meta-*`). Without it: 12 px, and the rest as the
    /// header's text.
    pub const fn record_meta(self, style: TextStyle) -> Self {
        self.with(52, style)
    }

    /// The name of a step of [`Steps`](crate::Steps), and the number in its mark
    /// (`--text-step-*`). Without it: 12 px, line 1.33, weight 600.
    pub const fn step(self, style: TextStyle) -> Self {
        self.with(53, style)
    }

    /// The caption under a step's name, such as its date (`--text-step-caption-*`). Without
    /// it: 11 px, line 1.27.
    pub const fn step_caption(self, style: TextStyle) -> Self {
        self.with(54, style)
    }

    /// The title of a [`Callout`](crate::Callout) (`--text-callout-title-*`). Without it: 14 px,
    /// line 1.43, weight 700.
    pub const fn callout_title(self, style: TextStyle) -> Self {
        self.with(55, style)
    }

    /// The figure inside a [`Radial`](crate::Radial) (`--text-radial-*`). Without it: 12 px,
    /// line 1.33, weight 700.
    pub const fn radial(self, style: TextStyle) -> Self {
        self.with(56, style)
    }

    /// The text of an activity card, its summary and its body (`--text-activity-*`). Without
    /// it: 14 px, line 20 px, weight 400.
    pub const fn activity(self, style: TextStyle) -> Self {
        self.with(57, style)
    }

    /// An activity card's title (`--text-activity-title-*`). Without it: 14 px, line 20 px,
    /// weight 600.
    pub const fn activity_title(self, style: TextStyle) -> Self {
        self.with(58, style)
    }

    /// An activity card's facts, a call's outcome, a system row and a file row
    /// (`--text-activity-meta-*`). Without it: 13 px, line 18 px, weight 400.
    pub const fn activity_meta(self, style: TextStyle) -> Self {
        self.with(59, style)
    }

    /// An activity card's time, pin and quote note, and a recording's time
    /// (`--text-activity-time-*`). Without it: 12 px, line 16 px, weight 400.
    pub const fn activity_time(self, style: TextStyle) -> Self {
        self.with(60, style)
    }

    /// A [labelled line](crate::Separator::labelled)'s label (`--text-divider-*`). Without it:
    /// 12 px, line 16 px, weight 700.
    pub const fn divider(self, style: TextStyle) -> Self {
        self.with(61, style)
    }

    /// A [`Composer`](crate::Composer)'s kinds (`--text-composer-kind-*`). Without it: 13 px,
    /// line 18 px, weight 600.
    pub const fn composer_kind(self, style: TextStyle) -> Self {
        self.with(62, style)
    }

    /// The text of a [large badge](crate::Badge::size) (`--text-badge-lg-*`). Without it: the
    /// badge's own step, but on a 16 px line.
    pub const fn badge_lg(self, style: TextStyle) -> Self {
        self.with(63, style)
    }

    /// The initials of an [`Avatar`](crate::Avatar) of the default size (`--text-avatar-*`).
    /// Without it: 12 px, 600, on the line of the text around it. The other sizes take its
    /// weight, line, tracking and face, each keeping its own size, unless given a step of
    /// their own.
    pub const fn avatar(self, style: TextStyle) -> Self {
        self.with(64, style)
    }

    /// The initials of an extra small avatar (`--text-avatar-xs-*`). Without it: 9 px, and the
    /// rest the `avatar` step's.
    pub const fn avatar_xs(self, style: TextStyle) -> Self {
        self.with(65, style)
    }

    /// The initials of a small avatar (`--text-avatar-sm-*`). Without it: 10 px, and the rest
    /// the `avatar` step's.
    pub const fn avatar_sm(self, style: TextStyle) -> Self {
        self.with(66, style)
    }

    /// The initials of a large avatar (`--text-avatar-lg-*`). Without it: 15 px, and the rest
    /// the `avatar` step's.
    pub const fn avatar_lg(self, style: TextStyle) -> Self {
        self.with(67, style)
    }

    /// An [`Alert`](crate::Alert)'s title (`--text-alert-title-*`). Without it: weight 500, at
    /// the size and on the line of the alert's text.
    pub const fn alert_title(self, style: TextStyle) -> Self {
        self.with(68, style)
    }

    /// [Strong](crate::Text::strong) text (`--text-strong-*`): its weight, and its size, line,
    /// tracking and face where the text has none of its own (a muted text keeps its size).
    /// Without it: weight 500, the rest the text's own.
    pub const fn strong(self, style: TextStyle) -> Self {
        self.with(69, style)
    }

    /// A button of the small size (`--text-button-sm-*`). Without it: 13 px, and the rest the
    /// `button` step's.
    pub const fn button_sm(self, style: TextStyle) -> Self {
        self.with(70, style)
    }

    /// The words of a [`Callout`](crate::Callout), under its title (`--text-callout-body-*`).
    /// Without it: the `small` step's size, weight and line (13 px, 500, line 1.38).
    pub const fn callout_body(self, style: TextStyle) -> Self {
        self.with(71, style)
    }

    /// A record's [tag chips](crate::TagChips) (`--text-tag-*`). Without it: the `badge`
    /// step's.
    pub const fn tag(self, style: TextStyle) -> Self {
        self.with(72, style)
    }

    /// The longest short-form segments the type scale can write (`-t`, `-u`, `-v` and `-x`).
    pub(crate) const FORM_MOST: usize = (2 + FIRST_STEPS * STEP_FORM)
        + (2 + (SECOND_STEPS - FIRST_STEPS) * STEP_FORM)
        + (2 + (ACTIVITY_STEPS_AT - SECOND_STEPS) * STEP_FORM)
        + (2 + (STEPS - ACTIVITY_STEPS_AT) * STEP_FORM);

    /// Whether no kind of text has a style of its own.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|style| *style == TextStyle::new())
    }
}

/// Each kind of text: its custom properties' stem, its letter in the short form and the
/// method that sets it.
const STEP_TABLE: [(&str, char, &str); STEPS] = [
    ("text-page-title", 'a', "page_title"),
    ("text-h1", 'b', "h1"),
    ("text-h2", 'c', "h2"),
    ("text-h3", 'd', "h3"),
    ("text-h4", 'e', "h4"),
    ("text-card-title", 'f', "card_title"),
    ("text-brand", 'g', "brand"),
    ("text-body", 'h', "body"),
    ("text-label", 'i', "label"),
    ("text-button", 'j', "button"),
    ("text-badge", 'k', "badge"),
    ("text-input", 'l', "input"),
    ("text-breadcrumb", 'm', "breadcrumb"),
    ("text-stat-value", 'n', "stat_value"),
    ("text-table-head", 'o', "table_head"),
    ("text-sidebar-user", 'p', "sidebar_user"),
    // `q` stays unused: a test holds it as a key no step has.
    ("text-page-title-mono", 'r', "page_title_mono"),
    ("text-item-title", 's', "item_title"),
    ("text-item-description", 't', "item_description"),
    ("text-stat-hero", 'u', "stat_hero"),
    ("text-small", 'v', "small"),
    ("text-caption", 'w', "caption"),
    ("text-sidebar-label", 'x', "sidebar_label"),
    ("text-segment", 'y', "segment"),
    // The steps from here on are in the second group, whose keys start again at `a`.
    ("text-timeline-time", 'a', "timeline_time"),
    ("text-timeline-title", 'b', "timeline_title"),
    ("text-timeline-detail", 'c', "timeline_detail"),
    ("text-fact-label", 'd', "fact_label"),
    ("text-fact-value", 'e', "fact_value"),
    ("text-fact-detail", 'f', "fact_detail"),
    ("text-auth-brand", 'g', "auth_brand"),
    ("text-auth-heading", 'h', "auth_heading"),
    ("text-auth-lead", 'i', "auth_lead"),
    ("text-auth-input", 'j', "auth_input"),
    ("text-auth-link", 'k', "auth_link"),
    ("text-stepper-value", 'l', "stepper_value"),
    ("text-record-title", 'm', "record_title"),
    ("text-toned", 'n', "toned"),
    ("text-required", 'o', "required"),
    ("text-placeholder", 'p', "placeholder"),
    ("text-nav-current", 'q', "nav_current"),
    ("text-sidebar-count", 'r', "sidebar_count"),
    ("text-chip", 's', "chip"),
    ("text-chip-count", 't', "chip_count"),
    ("text-inline-link", 'u', "inline_link"),
    ("text-toast-action", 'v', "toast_action"),
    ("text-detail-key", 'w', "detail_key"),
    ("text-detail-value", 'x', "detail_value"),
    ("text-touch-input", 'y', "touch_input"),
    // The steps from here on are in the third group, `v`, whose keys start again at `a`.
    ("text-tab", 'a', "tab"),
    ("text-tab-current", 'b', "tab_current"),
    ("text-tab-count", 'c', "tab_count"),
    ("text-record-meta", 'd', "record_meta"),
    ("text-step", 'e', "step"),
    ("text-step-caption", 'f', "step_caption"),
    ("text-callout-title", 'g', "callout_title"),
    ("text-radial", 'h', "radial"),
    // The activity stream's steps, in the fourth group, `x`, whose keys start again at `a`.
    ("text-activity", 'a', "activity"),
    ("text-activity-title", 'b', "activity_title"),
    ("text-activity-meta", 'c', "activity_meta"),
    ("text-activity-time", 'd', "activity_time"),
    ("text-divider", 'e', "divider"),
    ("text-composer-kind", 'f', "composer_kind"),
    ("text-badge-lg", 'g', "badge_lg"),
    ("text-avatar", 'h', "avatar"),
    ("text-avatar-xs", 'i', "avatar_xs"),
    ("text-avatar-sm", 'j', "avatar_sm"),
    ("text-avatar-lg", 'k', "avatar_lg"),
    ("text-alert-title", 'l', "alert_title"),
    ("text-strong", 'm', "strong"),
    ("text-button-sm", 'n', "button_sm"),
    ("text-callout-body", 'o', "callout_body"),
    ("text-tag", 'p', "tag"),
];

/// The kinds of text that take the style of a shared step when the theme gives them none of
/// their own: the follower's stem, the step it follows and the values it takes from it. A
/// value the follower sets itself is kept; one the shared step leaves unset is left to the
/// toolkit. A breadcrumb's weight is its current page's alone, so it takes none.
const FOLLOWS: [(&str, &str, &[&str]); 2] = [
    (
        "text-badge",
        "text-caption",
        &["size", "line", "weight", "tracking", "face"],
    ),
    (
        "text-breadcrumb",
        "text-small",
        &["size", "line", "tracking", "face"],
    ),
];

/// Each value of a text style: its custom property's suffix, its kind and its method.
const FIELD_TABLE: [(&str, Kind, &str); FIELDS] = [
    ("size", Kind::Size, "px"),
    ("line", Kind::Line, "line"),
    ("weight", Kind::Weight, "weight"),
    ("tracking", Kind::Tracking, "tracking"),
    ("face", Kind::Face, "face"),
];

/// Control heights in px, by [`Size`](crate::Size) step: buttons, toggles and the items of a
/// toggle group, the width of an icon-only one, and segmented tabs, whose track is the step's
/// height. A step you don't set keeps the toolkit's: 24, 28, 32 and 36 px, scaled by the
/// theme's density.
///
/// ```
/// use navree_ui::theme::ControlSizes;
///
/// let controls = ControlSizes::new().sm(32).md(36).lg(48);
/// assert_ne!(controls, ControlSizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ControlSizes([Option<i32>; 4]);

impl ControlSizes {
    /// Every step the toolkit's.
    pub const fn new() -> Self {
        Self([None; 4])
    }

    /// `Size::Xs`, from 16 to 64 px.
    pub const fn xs(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// `Size::Sm`, from 16 to 64 px.
    pub const fn sm(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The default size, from 16 to 64 px.
    pub const fn md(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// `Size::Lg`, from 16 to 64 px.
    pub const fn lg(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }
}

/// Field heights in px by [`Size`](crate::Size) step, inner padding, label gap, textarea
/// minimum height and touch height: inputs, input groups, native selects, the select and
/// combobox controls and the phone input. A field takes a step with `Input::size`, so one
/// page can draw 44 px fields and the rest 36 px. Without them: the control heights, 10 px
/// of padding, 6 px between a label and its field, and a 72 px minimum textarea height.
///
/// ```
/// use navree_ui::theme::FieldSizes;
///
/// let fields = FieldSizes::new().md(40).lg(44).padding_x(14).label_gap(8);
/// assert_ne!(fields, FieldSizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct FieldSizes([Option<i32>; 5], [Option<i32>; 3]);

impl FieldSizes {
    /// Every step the toolkit's.
    pub const fn new() -> Self {
        Self([None; 5], [None; 3])
    }

    /// `Size::Xs`, from 16 to 64 px.
    pub const fn xs(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// `Size::Sm`, from 16 to 64 px.
    pub const fn sm(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The default size, from 16 to 64 px.
    pub const fn md(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// `Size::Lg`, from 16 to 64 px.
    pub const fn lg(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }

    /// The space between a field's edge and its text, from 0 to 32 px.
    pub const fn padding_x(mut self, px: u16) -> Self {
        self.0[4] = Some(px as i32);
        self
    }

    /// The space between a field's label, control and hint, from 0 to 32 px (`--field-gap`).
    /// Without it: 6 px.
    pub const fn label_gap(mut self, px: u16) -> Self {
        self.1[0] = Some(px as i32);
        self
    }

    /// The least height of a text area, from 32 to 320 px (`--textarea-min-h`). Without it:
    /// 72 px.
    pub const fn textarea_min_height(mut self, px: u16) -> Self {
        self.1[1] = Some(px as i32);
        self
    }

    /// A field's height on phones, from 24 to 72 px (`--field-touch-h`). Without it: the
    /// field's own height.
    pub const fn touch_height(mut self, px: u16) -> Self {
        self.1[2] = Some(px as i32);
        self
    }
}

/// The sidebar's sizes in px. Without them: 256 px wide, 48 px collapsed to icons, 8 px
/// insets, 8 px between its blocks and 32 px items.
///
/// ```
/// use navree_ui::theme::SidebarSizes;
///
/// let sidebar = SidebarSizes::new().width(248).inset_y(16).inset_x(12).gap(18).item_height(36);
/// assert_ne!(sidebar, SidebarSizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct SidebarSizes([Option<i32>; 5], [Option<i32>; 8], [Option<i32>; 4]);

impl SidebarSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 5], [None; 8], [None; 4])
    }

    /// Its width open, from 160 to 400 px (`--sidebar-w`).
    pub const fn width(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The space above its first block and below its last, from 0 to 64 px.
    pub const fn inset_y(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The space at its sides, from 0 to 64 px.
    pub const fn inset_x(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The space between its blocks (the brand, a slot under it, each group of links, the
    /// footer), from 0 to 64 px.
    pub const fn gap(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }

    /// The height of each of its links, from 20 to 64 px.
    pub const fn item_height(mut self, px: u16) -> Self {
        self.0[4] = Some(px as i32);
        self
    }

    /// The height of the label over a group of links, from 12 to 64 px. Without it: 32 px.
    pub const fn label_height(mut self, px: u16) -> Self {
        self.1[0] = Some(px as i32);
        self
    }

    /// The space under the text of that label, inside its height, from 0 to 32 px. Without it:
    /// none.
    pub const fn label_padding_bottom(mut self, px: u16) -> Self {
        self.1[1] = Some(px as i32);
        self
    }

    /// The space at the sides of a link and of a group's label, from 0 to 32 px. Without it:
    /// 8 px.
    pub const fn item_padding_x(mut self, px: u16) -> Self {
        self.1[2] = Some(px as i32);
        self
    }

    /// The space between a link's icon and its words, from 0 to 32 px. Without it: 8 px.
    pub const fn item_gap(mut self, px: u16) -> Self {
        self.1[3] = Some(px as i32);
        self
    }

    /// The height of the signed-in person's row, from 24 to 96 px. Without it: its content's,
    /// 40 px with a 32 px avatar.
    pub const fn user_height(mut self, px: u16) -> Self {
        self.1[4] = Some(px as i32);
        self
    }

    /// The space at the sides of the person's row, from 0 to 32 px. Without it: 4 px.
    pub const fn user_padding_x(mut self, px: u16) -> Self {
        self.1[5] = Some(px as i32);
        self
    }

    /// The space between the person's avatar and their name, from 0 to 32 px. Without it: 8 px.
    pub const fn user_gap(mut self, px: u16) -> Self {
        self.1[6] = Some(px as i32);
        self
    }

    /// The padding of a card in the sidebar's foot slot, from 0 to 64 px. Without it: the
    /// cards'.
    pub const fn card_padding(mut self, px: u16) -> Self {
        self.1[7] = Some(px as i32);
        self
    }

    /// Its width collapsed to icons, from 32 to 96 px (`--sidebar-w-icon`). Without it: 48 px.
    pub const fn rail_width(mut self, px: u16) -> Self {
        self.2[0] = Some(px as i32);
        self
    }

    /// The height of a link's count when drawn as a chip, from 12 to 32 px
    /// (`--sidebar-count-h`). Without it: 16 px.
    pub const fn count_height(mut self, px: u16) -> Self {
        self.2[1] = Some(px as i32);
        self
    }

    /// The dot width of a dotted group label rule, from 1 to 8 px (`--sidebar-rule-dot`).
    /// Without it: 1 px.
    pub const fn rule_dot(mut self, px: u16) -> Self {
        self.2[2] = Some(px as i32);
        self
    }

    /// The gap between dots of a dotted group label rule, from 1 to 16 px
    /// (`--sidebar-rule-gap`). Without it: 4 px.
    pub const fn rule_gap(mut self, px: u16) -> Self {
        self.2[3] = Some(px as i32);
        self
    }
}

/// The top bar's sizes in px. Without them: 48 px high, 12 px at its sides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct TopbarSizes([Option<i32>; 2], [Option<i32>; 1]);

impl TopbarSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 2], [None; 1])
    }

    /// Its height, from 32 to 96 px (`--topbar-h`).
    pub const fn height(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The space at its sides, from 0 to 64 px.
    pub const fn inset_x(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// Its height on phones, from 32 to 96 px (`--topbar-h-phone`). Without it: its height.
    pub const fn phone_height(mut self, px: u16) -> Self {
        self.1[0] = Some(px as i32);
        self
    }
}

/// The page's sizes in px, in the app shell. Without them: 24 px of padding, 16 px between
/// its parts, and as wide as the window allows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct PageSizes([Option<i32>; 5]);

impl PageSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 5])
    }

    /// The space above its content, from 0 to 96 px.
    pub const fn padding_top(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The space at its sides, from 0 to 96 px.
    pub const fn padding_x(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The space below its content, from 0 to 96 px.
    pub const fn padding_bottom(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The space between its parts (its heading and each block), from 0 to 64 px.
    pub const fn gap(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }

    /// The most it is wide, its padding included, from 480 to 2400 px: on a wider window it
    /// stands in the middle.
    pub const fn max_width(mut self, px: u16) -> Self {
        self.0[4] = Some(px as i32);
        self
    }
}

/// The padding of cards, stats and record headers in px. Without them: 16 px for cards and
/// stats, 12 px and 16 px for a record header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct CardSizes([Option<i32>; 3], [Option<i32>; 2]);

impl CardSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 3], [None; 2])
    }

    /// A card's padding, around its header, its content and its footer, from 0 to 64 px.
    pub const fn padding(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// A stat's padding above and below, from 0 to 64 px.
    pub const fn stat_padding_y(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// A stat's padding at its sides, from 0 to 64 px.
    pub const fn stat_padding_x(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// A record header's padding above and below, from 0 to 64 px (`--record-py`). Without
    /// it: 12 px.
    pub const fn record_padding_y(mut self, px: u16) -> Self {
        self.1[0] = Some(px as i32);
        self
    }

    /// A record header's padding at its sides, from 0 to 64 px (`--record-px`). Without it:
    /// 16 px.
    pub const fn record_padding_x(mut self, px: u16) -> Self {
        self.1[1] = Some(px as i32);
        self
    }
}

/// An empty or state block's sizes in px. Without them: 32 px above and below, 24 px at the
/// sides, and a 32 px icon box (40 px on a state block).
///
/// ```
/// use navree_ui::theme::EmptySizes;
///
/// let empty = EmptySizes::new().padding_y(40).padding_x(24).media(44);
/// assert_ne!(empty, EmptySizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct EmptySizes([Option<i32>; 3]);

impl EmptySizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 3])
    }

    /// The padding above and below, from 0 to 128 px (`--empty-py`). Without it: 32 px.
    pub const fn padding_y(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The padding at the sides, from 0 to 128 px (`--empty-px`). Without it: 24 px.
    pub const fn padding_x(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The side of the icon box, from 16 to 96 px (`--empty-media-size`). Without it: 32 px
    /// on an empty block, 40 px on a state block.
    pub const fn media(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }
}

/// Filter chips' sizes in px. Without them: the xs control height, 8 px start padding, 10 px
/// end padding and 6 px between items inside a chip.
///
/// ```
/// use navree_ui::theme::ChipSizes;
///
/// let chips = ChipSizes::new().height(28).padding_start(10).padding_end(12).gap(6);
/// assert_ne!(chips, ChipSizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ChipSizes([Option<i32>; 4]);

impl ChipSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 4])
    }

    /// A chip's height, from 16 to 64 px (`--chip-h`). Without it: `--control-xs` (24 px).
    pub const fn height(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The padding at a chip's start, from 0 to 32 px (`--chip-ps`). Without it: 8 px.
    pub const fn padding_start(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The padding at a chip's end, from 0 to 32 px (`--chip-pe`). Without it: 10 px.
    pub const fn padding_end(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The space between a chip's dot, label and count, from 0 to 32 px (`--chip-gap`).
    /// Without it: 6 px.
    pub const fn gap(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }
}

/// An activity stream's sizes in px: its [`ActivityCard`](crate::ActivityCard)s, the gap
/// between entries, a recording's track, file rows and the labelled lines. Without them: the
/// values each method names.
///
/// ```
/// use navree_ui::theme::ActivitySizes;
///
/// let activity = ActivitySizes::new().padding(14).kind(32).stream_gap(12);
/// assert_ne!(activity, ActivitySizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ActivitySizes([Option<i32>; 11]);

impl ActivitySizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 11])
    }

    /// A card's padding, from 0 to 32 px (`--activity-pad`). Without it: 12 px.
    pub const fn padding(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// A compact card's padding above and below, from 0 to 32 px (`--activity-pad-compact`).
    /// Without it: 8 px.
    pub const fn compact_padding(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The space between a card's round mark and its text, from 0 to 32 px (`--activity-gap`).
    /// Without it: 10 px.
    pub const fn gap(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The round mark of a card's kind, and its head's least height, from 16 to 48 px
    /// (`--activity-kind`). Without it: 28 px.
    pub const fn kind(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }

    /// The space between a card's parts, from 0 to 24 px (`--activity-row-gap`). Without it:
    /// 6 px.
    pub const fn row_gap(mut self, px: u16) -> Self {
        self.0[4] = Some(px as i32);
        self
    }

    /// The space between the entries of a stream, from 0 to 32 px (`--activity-stream-gap`).
    /// Without it: 8 px.
    pub const fn stream_gap(mut self, px: u16) -> Self {
        self.0[5] = Some(px as i32);
        self
    }

    /// The padding above and below a quote, from 0 to 24 px (`--activity-inset-y`). Without
    /// it: 8 px.
    pub const fn inset_y(mut self, px: u16) -> Self {
        self.0[6] = Some(px as i32);
        self
    }

    /// The padding at the sides of a quote, a recording and a file row, from 0 to 32 px
    /// (`--activity-inset-x`). Without it: 10 px.
    pub const fn inset_x(mut self, px: u16) -> Self {
        self.0[7] = Some(px as i32);
        self
    }

    /// A recording's track, from 1 to 12 px (`--activity-track-h`). Without it: 4 px.
    pub const fn track_height(mut self, px: u16) -> Self {
        self.0[8] = Some(px as i32);
        self
    }

    /// A file row's height, from 20 to 64 px (`--activity-file-h`). Without it: 32 px.
    pub const fn file_height(mut self, px: u16) -> Self {
        self.0[9] = Some(px as i32);
        self
    }

    /// The space between a labelled line's label and its line, from 0 to 32 px
    /// (`--divider-gap`). Without it: 8 px.
    pub const fn divider_gap(mut self, px: u16) -> Self {
        self.0[10] = Some(px as i32);
        self
    }
}

/// A [`Composer`](crate::Composer)'s sizes in px. Without them: the values each method names.
///
/// ```
/// use navree_ui::theme::ComposerSizes;
///
/// let composer = ComposerSizes::new().kind_height(40).text_min_height(80);
/// assert_ne!(composer, ComposerSizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ComposerSizes([Option<i32>; 6]);

impl ComposerSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 6])
    }

    /// A kind's height in the row of kinds, from 24 to 64 px (`--composer-kind-h`). Without
    /// it: 36 px.
    pub const fn kind_height(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The padding at a kind's sides, from 0 to 32 px (`--composer-kind-px`). Without it: 8 px.
    pub const fn kind_padding_x(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The text box's least height, from 32 to 320 px (`--composer-text-min-h`). Without it:
    /// 64 px.
    pub const fn text_min_height(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The padding above and below the text, from 0 to 32 px (`--composer-pad-y`). Without
    /// it: 10 px.
    pub const fn padding_y(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }

    /// The padding at the sides of the text, the row of fields and the foot's start, from 0
    /// to 32 px (`--composer-pad-x`). Without it: 12 px.
    pub const fn padding_x(mut self, px: u16) -> Self {
        self.0[4] = Some(px as i32);
        self
    }

    /// The space between the foot's parts and the row's fields, from 0 to 32 px
    /// (`--composer-foot-gap`). Without it: 8 px.
    pub const fn foot_gap(mut self, px: u16) -> Self {
        self.0[5] = Some(px as i32);
        self
    }
}

/// A data table's sizes, in px. Each is read where the table is drawn, behind the toolkit's own
/// value, so a size you leave out keeps it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct TableSizes([Option<i32>; 4]);

impl TableSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 4])
    }

    /// The height of a row at the default density, from 24 to 96 px. The compact and spacious
    /// densities keep their own. Without it: 3 rem.
    pub const fn row_height(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The height of the heading row, from 24 to 96 px. Without it: 2.75 rem.
    pub const fn head_height(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The padding at the start and end of a cell and of a heading, from 0 to 48 px. Without it:
    /// 0.75 rem.
    pub const fn padding_x(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The padding above and below the text of a body cell, from 0 to 48 px. A row is at least as
    /// tall as its height: this is what a cell of several lines keeps around them. A heading has
    /// none, its height being its own. Without it: none.
    pub const fn padding_y(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }
}

/// How many sizes a shape can set in the sizes' own group.
const SIZES: usize = 25;

/// How many sizes it can set in the group after it, which the sizes' own, with every key taken,
/// has no room beside.
const MORE: usize = 24;

/// How many sizes it can set in the third sizes group (`-b`).
const EXTRA: usize = 24;

/// How many sizes it can set in the group of a record page's parts and the tabs (`-d`).
const RECORD: usize = 18;

/// A record page's sizes, in px: its header's facts, its steps, its select menu, its pips, and
/// the parts of its side column. Each is read where the part is drawn, behind the toolkit's own
/// value, so a size you leave out keeps it.
///
/// ```
/// use navree_ui::theme::RecordSizes;
///
/// let record = RecordSizes::new().fact_gap_x(16).step_mark(24).tag_height(22);
/// assert_ne!(record, RecordSizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct RecordSizes([Option<i32>; 11]);

impl RecordSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 11])
    }

    /// The space between a record header's title and its facts, from 0 to 32 px
    /// (`--record-gap`). Without it: 6 px.
    pub const fn gap(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The space between a record header's facts on one line, from 0 to 48 px
    /// (`--record-meta-gap-x`). Without it: 14 px.
    pub const fn fact_gap_x(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The space between the lines of a record header's facts, from 0 to 32 px
    /// (`--record-meta-gap-y`). Without it: 4 px.
    pub const fn fact_gap_y(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The least height of a record header's fact, from 12 to 48 px (`--record-fact-h`).
    /// Without it: its text's.
    pub const fn fact_height(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }

    /// The mark of a step of [`Steps`](crate::Steps), from 12 to 48 px (`--step-mark`). Without
    /// it: 24 px.
    pub const fn step_mark(mut self, px: u16) -> Self {
        self.0[4] = Some(px as i32);
        self
    }

    /// The width of a [`SelectMenu`](crate::SelectMenu)'s box, from 64 to 480 px
    /// (`--select-menu-w`). Without it: 144 px.
    pub const fn select_menu_width(mut self, px: u16) -> Self {
        self.0[5] = Some(px as i32);
        self
    }

    /// A pip of [`Pips`](crate::Pips), from 8 to 32 px (`--pip`). Without it: 14 px.
    pub const fn pip(mut self, px: u16) -> Self {
        self.0[6] = Some(px as i32);
        self
    }

    /// The circle of a [`Callout`](crate::Callout)'s icon, from 16 to 64 px (`--callout-icon`).
    /// Without it: 32 px.
    pub const fn callout_icon(mut self, px: u16) -> Self {
        self.0[7] = Some(px as i32);
        self
    }

    /// The least height of a row of an [`ItemList`](crate::ItemList), from 16 to 96 px
    /// (`--item-min-h`). Without it: 36 px.
    pub const fn item_min_height(mut self, px: u16) -> Self {
        self.0[8] = Some(px as i32);
        self
    }

    /// The least height of a row of [`Checks`](crate::Checks), from 16 to 64 px (`--check-h`).
    /// Without it: 30 px.
    pub const fn check_height(mut self, px: u16) -> Self {
        self.0[9] = Some(px as i32);
        self
    }

    /// The height of a tag of [`TagChips`](crate::TagChips), from 14 to 48 px (`--tag-h`).
    /// Without it: 20 px.
    pub const fn tag_height(mut self, px: u16) -> Self {
        self.0[10] = Some(px as i32);
        self
    }
}

/// The sizes of tabs and their counts, in px. Each is read where the tabs are drawn, behind the
/// toolkit's own value, so a size you leave out keeps it.
///
/// ```
/// use navree_ui::theme::TabSizes;
///
/// let tabs = TabSizes::new().height(40).padding_x(4).gap(6).list_gap(20).line_inset(0);
/// assert_ne!(tabs, TabSizes::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct TabSizes([Option<i32>; 7]);

impl TabSizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self([None; 7])
    }

    /// A tab's height, from 20 to 64 px (`--tab-h`). Without it: 36 px.
    pub const fn height(mut self, px: u16) -> Self {
        self.0[0] = Some(px as i32);
        self
    }

    /// The padding at a tab's sides, from 0 to 32 px (`--tab-px`). Without it: 12 px.
    pub const fn padding_x(mut self, px: u16) -> Self {
        self.0[1] = Some(px as i32);
        self
    }

    /// The space between a tab's icon, label and count, from 0 to 24 px (`--tab-gap`). Without
    /// it: 8 px.
    pub const fn gap(mut self, px: u16) -> Self {
        self.0[2] = Some(px as i32);
        self
    }

    /// The space between the tabs, from 0 to 32 px (`--tab-list-gap`). Without it: 2 px.
    pub const fn list_gap(mut self, px: u16) -> Self {
        self.0[3] = Some(px as i32);
        self
    }

    /// How far in from a tab's sides the line under the open tab of underlined tabs stops,
    /// from 0 to 32 px (`--tab-line-inset`). Without it: 12 px.
    pub const fn line_inset(mut self, px: u16) -> Self {
        self.0[4] = Some(px as i32);
        self
    }

    /// The height of a tab's count, and its least width, from 12 to 32 px (`--tab-count-h`).
    /// Without it: 18 px high, as wide as its figures.
    pub const fn count_height(mut self, px: u16) -> Self {
        self.0[5] = Some(px as i32);
        self
    }

    /// The padding at the sides of a tab's count, from 0 to 16 px (`--tab-count-px`). Without
    /// it: 5 px.
    pub const fn count_padding_x(mut self, px: u16) -> Self {
        self.0[6] = Some(px as i32);
        self
    }
}

/// How many sizes it can set in the activity stream's group (`-g`).
const STREAM: usize = 17;

/// The sizes of controls, fields, badges, the shell, the page, cards, empty blocks and
/// chips, in px. A size you don't set keeps the toolkit's, which follows the theme's density;
/// one you set is the pixels you give, whatever the density.
///
/// ```
/// use navree_ui::theme::{ControlSizes, FieldSizes, PageSizes, SidebarSizes, Sizes, TopbarSizes};
///
/// let sizes = Sizes::new()
///     .controls(ControlSizes::new().sm(32).md(36).lg(48))
///     .fields(FieldSizes::new().md(40).lg(44).padding_x(14))
///     .sidebar(SidebarSizes::new().width(248).inset_y(16).inset_x(12).gap(18).item_height(36))
///     .topbar(TopbarSizes::new().height(60).inset_x(32))
///     .page(PageSizes::new().padding_top(28).padding_x(32).padding_bottom(40).gap(24).max_width(1240));
/// assert!(!sizes.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Sizes(
    [Option<i32>; SIZES],
    [Option<i32>; MORE],
    [Option<i32>; EXTRA],
    [Option<i32>; RECORD],
    [Option<i32>; STREAM],
);

impl Sizes {
    /// Every size the toolkit's.
    pub const fn new() -> Self {
        Self(
            [None; SIZES],
            [None; MORE],
            [None; EXTRA],
            [None; RECORD],
            [None; STREAM],
        )
    }

    const fn put_record<const N: usize>(mut self, from: usize, part: [Option<i32>; N]) -> Self {
        let mut at = 0;
        while at < N {
            self.3[from + at] = part[at];
            at += 1;
        }
        self
    }

    /// A record page's sizes, in place of any set before.
    pub const fn record(self, record: RecordSizes) -> Self {
        self.put_record(0, record.0)
    }

    /// The sizes of tabs and their counts, in place of any set before.
    pub const fn tabs(self, tabs: TabSizes) -> Self {
        self.put_record(11, tabs.0)
    }

    const fn put_stream<const N: usize>(mut self, from: usize, part: [Option<i32>; N]) -> Self {
        let mut at = 0;
        while at < N {
            self.4[from + at] = part[at];
            at += 1;
        }
        self
    }

    const fn put_more<const N: usize>(mut self, from: usize, part: [Option<i32>; N]) -> Self {
        let mut at = 0;
        while at < N {
            self.1[from + at] = part[at];
            at += 1;
        }
        self
    }

    const fn put_extra<const N: usize>(mut self, from: usize, part: [Option<i32>; N]) -> Self {
        let mut at = 0;
        while at < N {
            self.2[from + at] = part[at];
            at += 1;
        }
        self
    }

    const fn put<const N: usize>(mut self, from: usize, part: [Option<i32>; N]) -> Self {
        let mut at = 0;
        while at < N {
            self.0[from + at] = part[at];
            at += 1;
        }
        self
    }

    /// The controls' heights, in place of any set before.
    pub const fn controls(self, controls: ControlSizes) -> Self {
        self.put(0, controls.0)
    }

    /// The fields' heights, padding and gaps, in place of any set before.
    pub const fn fields(self, fields: FieldSizes) -> Self {
        self.put(4, fields.0).put_extra(4, fields.1)
    }

    /// A badge's height, from 14 to 40 px. Without it: 20 px.
    pub const fn badge_height(mut self, px: u16) -> Self {
        self.0[9] = Some(px as i32);
        self
    }

    /// The side of an avatar of the default size, from 16 to 64 px. Without it: 32 px. The
    /// smaller and larger avatars keep their own sizes.
    pub const fn avatar(mut self, px: u16) -> Self {
        self.1[0] = Some(px as i32);
        self
    }

    /// The padding at the start and end of a badge, from 0 to 16 px. Without it: 6 px.
    pub const fn badge_padding_x(mut self, px: u16) -> Self {
        self.1[5] = Some(px as i32);
        self
    }

    /// The height of a [compact badge](crate::Badge::compact), from 14 to 40 px. Without it:
    /// 18 px.
    pub const fn badge_compact_height(mut self, px: u16) -> Self {
        self.1[6] = Some(px as i32);
        self
    }

    /// The padding at the start and end of a [compact badge](crate::Badge::compact), from 0
    /// to 16 px. Without it: 5 px.
    pub const fn badge_compact_padding_x(mut self, px: u16) -> Self {
        self.1[7] = Some(px as i32);
        self
    }

    /// The height of a [large badge](crate::Badge::size), from 14 to 40 px (`--badge-h-lg`).
    /// Without it: 24 px.
    pub const fn badge_height_lg(mut self, px: u16) -> Self {
        self.1[20] = Some(px as i32);
        self
    }

    /// The padding at the start and end of a [large badge](crate::Badge::size), from 0 to 16
    /// px (`--badge-px-lg`). Without it: 10 px.
    pub const fn badge_padding_x_lg(mut self, px: u16) -> Self {
        self.1[21] = Some(px as i32);
        self
    }

    /// The space between a [large badge](crate::Badge::size)'s dot or icon and its words, from 0
    /// to 16 px (`--badge-gap-lg`). Without it: 6 px.
    pub const fn badge_gap_lg(mut self, px: u16) -> Self {
        self.1[22] = Some(px as i32);
        self
    }

    /// The padding at the start of a [large badge](crate::Badge::size) that a dot or an icon
    /// leads, from 0 to 16 px (`--badge-ps-lg`). Without it: 8 px.
    pub const fn badge_padding_start_lg(mut self, px: u16) -> Self {
        self.1[23] = Some(px as i32);
        self
    }

    /// The gap between a control and its focus ring, from 0 to 8 px. A field's ring then sits
    /// outside its border, which stays; the toolkit draws a field's ring over its border.
    /// Without it: 2 px for every control but a field.
    pub const fn focus_offset(mut self, px: u16) -> Self {
        self.1[8] = Some(px as i32);
        self
    }

    /// The gap between a focused control and its outer ring when a ring focus look is chosen,
    /// from 0 to 8 px (`--focus-ring-gap`). Without it: 2 px.
    pub const fn focus_ring_gap(mut self, px: u16) -> Self {
        self.2[8] = Some(px as i32);
        self
    }

    /// The thickness of the outer focus ring when a ring focus look is chosen, from 1 to 8 px
    /// (`--focus-ring-w`). Without it: 2 px.
    pub const fn focus_ring_width(mut self, px: u16) -> Self {
        self.2[9] = Some(px as i32);
        self
    }

    /// The spread of the focus halo when a halo focus look is chosen, from 1 to 12 px
    /// (`--focus-halo-w`). Without it: 3 px.
    pub const fn focus_halo(mut self, px: u16) -> Self {
        self.2[10] = Some(px as i32);
        self
    }

    /// The width of the stroke of an icon, from 1 to 3 px, to two places: the toolkit's icons
    /// are drawn with a line of one width, which a design may set a little thicker or thinner.
    /// Without it: 1.75 px.
    pub fn icon_stroke(mut self, width: f64) -> Self {
        self.1[9] = Some(scaled(width, 100.0));
        self
    }

    /// A data table's sizes, in place of any set before.
    pub const fn tables(self, tables: TableSizes) -> Self {
        self.put_more(1, tables.0)
    }

    /// The sidebar's sizes, in place of any set before.
    pub const fn sidebar(self, sidebar: SidebarSizes) -> Self {
        self.put(10, sidebar.0)
            .put_more(10, sidebar.1)
            .put_extra(0, sidebar.2)
    }

    /// The height of a [segmented button group](crate::ButtonGroup::segmented)'s track, from 24
    /// to 64 px. Without it: the default control's height.
    pub const fn segment_height(mut self, px: u16) -> Self {
        self.1[18] = Some(px as i32);
        self
    }

    /// The width of the column of times in a [plain timeline](crate::TimelineVariant::Plain),
    /// from 32 to 160 px. Without it: 72 px.
    pub const fn timeline_time_width(mut self, px: u16) -> Self {
        self.1[19] = Some(px as i32);
        self
    }

    /// The top bar's sizes, in place of any set before.
    pub const fn topbar(self, topbar: TopbarSizes) -> Self {
        self.put(15, topbar.0).put_extra(7, topbar.1)
    }

    /// The page's sizes, in place of any set before.
    pub const fn page(self, page: PageSizes) -> Self {
        self.put(17, page.0)
    }

    /// The padding of cards, stats and record headers, in place of any set before.
    pub const fn cards(self, cards: CardSizes) -> Self {
        self.put(22, cards.0).put_extra(11, cards.1)
    }

    /// Empty and state blocks' sizes, in place of any set before.
    pub const fn empty(self, empty: EmptySizes) -> Self {
        self.put_extra(13, empty.0)
    }

    /// Filter chips' sizes, in place of any set before.
    pub const fn chips(self, chips: ChipSizes) -> Self {
        self.put_extra(16, chips.0)
    }

    /// The gap between pairs of a stacked key-value list, from 0 to 64 px (`--kv-stack-gap`).
    /// Without it: 12 px.
    pub const fn stack_gap(mut self, px: u16) -> Self {
        self.2[20] = Some(px as i32);
        self
    }

    /// The gap between a key and its value in a stacked key-value list, from 0 to 32 px
    /// (`--kv-stack-inner`). Without it: 2 px.
    pub const fn stack_inner_gap(mut self, px: u16) -> Self {
        self.2[21] = Some(px as i32);
        self
    }

    /// The side of an extra small avatar, from 12 to 48 px (`--avatar-xs`). Without it: 20 px.
    pub const fn avatar_xs(mut self, px: u16) -> Self {
        self.2[22] = Some(px as i32);
        self
    }

    /// The space between an [`Alert`](crate::Alert)'s icon and its words and between its title
    /// and its description, from 0 to 32 px (`--alert-gap`). Without it: 2 px down and 10 px
    /// across.
    pub const fn alert_gap(mut self, px: u16) -> Self {
        self.2[23] = Some(px as i32);
        self
    }

    /// An activity stream's sizes, in place of any set before.
    pub const fn activity(self, activity: ActivitySizes) -> Self {
        self.put_stream(0, activity.0)
    }

    /// A composer's sizes, in place of any set before.
    pub const fn composer(self, composer: ComposerSizes) -> Self {
        self.put_stream(11, composer.0)
    }

    /// The longest short-form segments the third sizes group (`-b`) can write.
    pub(crate) const EXTRA_FORM_MOST: usize = 2 + EXTRA * (1 + Kind::Length(0, 0).width());

    /// The longest short-form segment the group of a record page's parts and the tabs (`-d`)
    /// can write.
    pub(crate) const RECORD_FORM_MOST: usize = 2 + RECORD * (1 + Kind::Length(0, 0).width());

    /// The longest short-form segment the activity stream's sizes group (`-g`) can write.
    pub(crate) const STREAM_FORM_MOST: usize = 2 + STREAM * (1 + Kind::Length(0, 0).width());

    /// The longest short-form segments all sizes groups (`-s`, `-a`, `-b`, `-d`, `-g`) can
    /// write.
    pub(crate) const FORM_MOST: usize = (2 + SIZES * (1 + Kind::Length(0, 0).width()))
        + (2 + (MORE - 1) * (1 + Kind::Length(0, 0).width()) + (1 + Kind::Stroke.width()))
        + Self::EXTRA_FORM_MOST
        + Self::RECORD_FORM_MOST
        + Self::STREAM_FORM_MOST;

    /// Whether no size is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
            && self.1.iter().all(Option::is_none)
            && self.2.iter().all(Option::is_none)
            && self.3.iter().all(Option::is_none)
            && self.4.iter().all(Option::is_none)
    }
}

/// Each size: its custom property, its least and most px, the builder it is set on (empty
/// for [`Sizes`] itself), its method, and whether the token layer writes it for every theme,
/// so a part of the page drawn in another theme gets that theme's from the layer.
const SIZE_TABLE: [(&str, u16, u16, &str, &str, bool); SIZES] = [
    ("control-xs", 16, 64, "ControlSizes", "xs", false),
    ("control-sm", 16, 64, "ControlSizes", "sm", false),
    ("control-md", 16, 64, "ControlSizes", "md", false),
    ("control-lg", 16, 64, "ControlSizes", "lg", false),
    ("field-xs", 16, 64, "FieldSizes", "xs", false),
    ("field-sm", 16, 64, "FieldSizes", "sm", false),
    ("field-md", 16, 64, "FieldSizes", "md", false),
    ("field-lg", 16, 64, "FieldSizes", "lg", false),
    ("field-px", 0, 32, "FieldSizes", "padding_x", false),
    ("badge-h", 14, 40, "", "badge_height", false),
    ("sidebar-w", 160, 400, "SidebarSizes", "width", true),
    ("sidebar-pad-y", 0, 64, "SidebarSizes", "inset_y", false),
    ("sidebar-pad-x", 0, 64, "SidebarSizes", "inset_x", false),
    ("sidebar-gap", 0, 64, "SidebarSizes", "gap", false),
    (
        "sidebar-item-h",
        20,
        64,
        "SidebarSizes",
        "item_height",
        false,
    ),
    ("topbar-h", 32, 96, "TopbarSizes", "height", true),
    ("topbar-px", 0, 64, "TopbarSizes", "inset_x", false),
    ("page-pad-top", 0, 96, "PageSizes", "padding_top", false),
    ("page-pad-x", 0, 96, "PageSizes", "padding_x", false),
    (
        "page-pad-bottom",
        0,
        96,
        "PageSizes",
        "padding_bottom",
        false,
    ),
    ("page-gap", 0, 64, "PageSizes", "gap", false),
    ("page-max", 480, 2400, "PageSizes", "max_width", false),
    ("card-pad", 0, 64, "CardSizes", "padding", false),
    ("stat-pad-y", 0, 64, "CardSizes", "stat_padding_y", false),
    ("stat-pad-x", 0, 64, "CardSizes", "stat_padding_x", false),
];

/// The sizes of the group after the sizes' own, in the same columns as [`SIZE_TABLE`]. The
/// avatar's keeps its key, so the short form of a theme that sets it reads as it did.
const MORE_TABLE: [(&str, u16, u16, &str, &str, bool); MORE] = [
    ("avatar", 16, 64, "", "avatar", false),
    ("table-row-h", 24, 96, "TableSizes", "row_height", false),
    ("table-head-h", 24, 96, "TableSizes", "head_height", false),
    ("table-pad-x", 0, 48, "TableSizes", "padding_x", false),
    ("table-pad-y", 0, 48, "TableSizes", "padding_y", false),
    ("badge-px", 0, 16, "", "badge_padding_x", false),
    ("badge-compact-h", 14, 40, "", "badge_compact_height", false),
    (
        "badge-compact-px",
        0,
        16,
        "",
        "badge_compact_padding_x",
        false,
    ),
    ("focus-offset", 0, 8, "", "focus_offset", false),
    // The one row whose value is a stroke's width, in hundredths: `slots` reads its kind from
    // its name.
    ("icon-stroke", 100, 300, "", "icon_stroke", false),
    (
        "sidebar-label-h",
        12,
        64,
        "SidebarSizes",
        "label_height",
        false,
    ),
    (
        "sidebar-label-pb",
        0,
        32,
        "SidebarSizes",
        "label_padding_bottom",
        false,
    ),
    (
        "sidebar-item-px",
        0,
        32,
        "SidebarSizes",
        "item_padding_x",
        false,
    ),
    ("sidebar-item-gap", 0, 32, "SidebarSizes", "item_gap", false),
    (
        "sidebar-user-h",
        24,
        96,
        "SidebarSizes",
        "user_height",
        false,
    ),
    (
        "sidebar-user-px",
        0,
        32,
        "SidebarSizes",
        "user_padding_x",
        false,
    ),
    ("sidebar-user-gap", 0, 32, "SidebarSizes", "user_gap", false),
    (
        "sidebar-card-pad",
        0,
        64,
        "SidebarSizes",
        "card_padding",
        false,
    ),
    ("segment-h", 24, 64, "", "segment_height", false),
    ("timeline-time-w", 32, 160, "", "timeline_time_width", false),
    ("badge-h-lg", 14, 40, "", "badge_height_lg", false),
    ("badge-px-lg", 0, 16, "", "badge_padding_x_lg", false),
    ("badge-gap-lg", 0, 16, "", "badge_gap_lg", false),
    ("badge-ps-lg", 0, 16, "", "badge_padding_start_lg", false),
];

/// The sizes of the third group (`-b`), in the same columns as [`SIZE_TABLE`].
const EXTRA_TABLE: [(&str, u16, u16, &str, &str, bool); EXTRA] = [
    ("sidebar-w-icon", 32, 96, "SidebarSizes", "rail_width", true),
    (
        "sidebar-count-h",
        12,
        32,
        "SidebarSizes",
        "count_height",
        false,
    ),
    ("sidebar-rule-dot", 1, 8, "SidebarSizes", "rule_dot", false),
    ("sidebar-rule-gap", 1, 16, "SidebarSizes", "rule_gap", false),
    ("field-gap", 0, 32, "FieldSizes", "label_gap", false),
    (
        "textarea-min-h",
        32,
        320,
        "FieldSizes",
        "textarea_min_height",
        false,
    ),
    ("field-touch-h", 24, 72, "FieldSizes", "touch_height", false),
    (
        "topbar-h-phone",
        32,
        96,
        "TopbarSizes",
        "phone_height",
        false,
    ),
    ("focus-ring-gap", 0, 8, "", "focus_ring_gap", false),
    ("focus-ring-w", 1, 8, "", "focus_ring_width", false),
    ("focus-halo-w", 1, 12, "", "focus_halo", false),
    ("record-py", 0, 64, "CardSizes", "record_padding_y", false),
    ("record-px", 0, 64, "CardSizes", "record_padding_x", false),
    ("empty-py", 0, 128, "EmptySizes", "padding_y", false),
    ("empty-px", 0, 128, "EmptySizes", "padding_x", false),
    ("empty-media-size", 16, 96, "EmptySizes", "media", false),
    ("chip-h", 16, 64, "ChipSizes", "height", false),
    ("chip-ps", 0, 32, "ChipSizes", "padding_start", false),
    ("chip-pe", 0, 32, "ChipSizes", "padding_end", false),
    ("chip-gap", 0, 32, "ChipSizes", "gap", false),
    ("kv-stack-gap", 0, 64, "", "stack_gap", false),
    ("kv-stack-inner", 0, 32, "", "stack_inner_gap", false),
    ("avatar-xs", 12, 48, "", "avatar_xs", false),
    ("alert-gap", 0, 32, "", "alert_gap", false),
];

/// The sizes of a record page's parts and the tabs (`-d`), in the same columns as
/// [`SIZE_TABLE`].
const RECORD_TABLE: [(&str, u16, u16, &str, &str, bool); RECORD] = [
    ("record-gap", 0, 32, "RecordSizes", "gap", false),
    (
        "record-meta-gap-x",
        0,
        48,
        "RecordSizes",
        "fact_gap_x",
        false,
    ),
    (
        "record-meta-gap-y",
        0,
        32,
        "RecordSizes",
        "fact_gap_y",
        false,
    ),
    ("record-fact-h", 12, 48, "RecordSizes", "fact_height", false),
    ("step-mark", 12, 48, "RecordSizes", "step_mark", false),
    (
        "select-menu-w",
        64,
        480,
        "RecordSizes",
        "select_menu_width",
        false,
    ),
    ("pip", 8, 32, "RecordSizes", "pip", false),
    ("callout-icon", 16, 64, "RecordSizes", "callout_icon", false),
    (
        "item-min-h",
        16,
        96,
        "RecordSizes",
        "item_min_height",
        false,
    ),
    ("check-h", 16, 64, "RecordSizes", "check_height", false),
    ("tag-h", 14, 48, "RecordSizes", "tag_height", false),
    ("tab-h", 20, 64, "TabSizes", "height", false),
    ("tab-px", 0, 32, "TabSizes", "padding_x", false),
    ("tab-gap", 0, 24, "TabSizes", "gap", false),
    ("tab-list-gap", 0, 32, "TabSizes", "list_gap", false),
    ("tab-line-inset", 0, 32, "TabSizes", "line_inset", false),
    ("tab-count-h", 12, 32, "TabSizes", "count_height", false),
    ("tab-count-px", 0, 16, "TabSizes", "count_padding_x", false),
];

/// The sizes of the activity stream's group (`-g`), in the same columns as [`SIZE_TABLE`].
const STREAM_TABLE: [(&str, u16, u16, &str, &str, bool); STREAM] = [
    ("activity-pad", 0, 32, "ActivitySizes", "padding", false),
    (
        "activity-pad-compact",
        0,
        32,
        "ActivitySizes",
        "compact_padding",
        false,
    ),
    ("activity-gap", 0, 32, "ActivitySizes", "gap", false),
    ("activity-kind", 16, 48, "ActivitySizes", "kind", false),
    ("activity-row-gap", 0, 24, "ActivitySizes", "row_gap", false),
    (
        "activity-stream-gap",
        0,
        32,
        "ActivitySizes",
        "stream_gap",
        false,
    ),
    ("activity-inset-y", 0, 24, "ActivitySizes", "inset_y", false),
    ("activity-inset-x", 0, 32, "ActivitySizes", "inset_x", false),
    (
        "activity-track-h",
        1,
        12,
        "ActivitySizes",
        "track_height",
        false,
    ),
    (
        "activity-file-h",
        20,
        64,
        "ActivitySizes",
        "file_height",
        false,
    ),
    ("divider-gap", 0, 32, "ActivitySizes", "divider_gap", false),
    (
        "composer-kind-h",
        24,
        64,
        "ComposerSizes",
        "kind_height",
        false,
    ),
    (
        "composer-kind-px",
        0,
        32,
        "ComposerSizes",
        "kind_padding_x",
        false,
    ),
    (
        "composer-text-min-h",
        32,
        320,
        "ComposerSizes",
        "text_min_height",
        false,
    ),
    ("composer-pad-y", 0, 32, "ComposerSizes", "padding_y", false),
    ("composer-pad-x", 0, 32, "ComposerSizes", "padding_x", false),
    (
        "composer-foot-gap",
        0,
        32,
        "ComposerSizes",
        "foot_gap",
        false,
    ),
];

/// The method on [`Sizes`] that takes each builder.
const SIZE_BUILDERS: [(&str, &str); 13] = [
    ("ControlSizes", "controls"),
    ("FieldSizes", "fields"),
    ("SidebarSizes", "sidebar"),
    ("TopbarSizes", "topbar"),
    ("PageSizes", "page"),
    ("CardSizes", "cards"),
    ("TableSizes", "tables"),
    ("EmptySizes", "empty"),
    ("ChipSizes", "chips"),
    ("RecordSizes", "record"),
    ("TabSizes", "tabs"),
    ("ActivitySizes", "activity"),
    ("ComposerSizes", "composer"),
];

/// How raised and floating parts stand off the page. A part's shadow is derived from the
/// palette's text colour in light mode and is a deeper black in dark mode; there is no glow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Elevation {
    /// Flat with a border, as the toolkit draws: no shadow.
    #[default]
    Flat,
    /// Two soft shadows: a small one under a raised part (the chosen segmented tab, the
    /// current sidebar link, a toggle that is on, the current button) and a wider one under a
    /// floating one (popovers, menus, dialogs, sheets, the select's list and a chart's tip).
    Soft,
}

impl Elevation {
    /// The longest short-form segment this group can write (`-ea1`).
    pub(crate) const FORM_MOST: usize = 2 + 1 + Kind::Elevation.width();

    const fn value(self) -> Option<i32> {
        match self {
            Self::Flat => None,
            Self::Soft => Some(1),
        }
    }
}

/// The raised shadow of [`Elevation::Soft`]: `;--shadow-raised:...`.
fn elevation_raised(spec: &super::ThemeSpec, out: &mut String) {
    let fg = spec.light.get(super::Token::Fg);
    let _ = write!(
        out,
        ";--shadow-raised:0 1px 2px light-dark(rgb({} {} {}/.08),rgb(0 0 0/.4))",
        fg.r, fg.g, fg.b
    );
}

/// The floating shadow of [`Elevation::Soft`]: `;--shadow-floating:...`.
fn elevation_floating(spec: &super::ThemeSpec, out: &mut String) {
    let fg = spec.light.get(super::Token::Fg);
    let _ = write!(
        out,
        ";--shadow-floating:0 1px 2px light-dark(rgb({0} {1} {2}/.04),rgb(0 0 0/.3)),0 16px 40px -16px light-dark(rgb({0} {1} {2}/.14),rgb(0 0 0/.55))",
        fg.r, fg.g, fg.b
    );
}

/// One layer of a [`Shadow`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ShadowLayer {
    x: i16,
    y: i16,
    blur: u16,
    spread: i16,
    light: (Rgb, u8),
    dark: (Rgb, u8),
    /// Whether the layer is drawn inside the part's edge, not outside it.
    inset: bool,
    /// The layer's own geometry in dark mode, where it has one: dark mode draws its colour
    /// there and light mode draws its colour at the layer's own.
    dark_at: Option<DarkGeometry>,
}

/// Where a [`Shadow`] layer stands in dark mode, when it stands elsewhere than in light mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct DarkGeometry {
    x: i16,
    y: i16,
    blur: u16,
    spread: i16,
    inset: bool,
}

impl DarkGeometry {
    /// How many values the short form packs the four lengths in: every x, y, blur and spread.
    const VALUES: u32 = 65 * 97 * 97 * 65;

    fn in_range(self) -> bool {
        (SHADOW_X_MIN..=SHADOW_X_MAX).contains(&self.x)
            && (SHADOW_Y_MIN..=SHADOW_Y_MAX).contains(&self.y)
            && self.blur <= SHADOW_BLUR_MAX
            && (SHADOW_SPREAD_MIN..=SHADOW_SPREAD_MAX).contains(&self.spread)
    }

    /// The four lengths as one number, written in [`SHADOW_DARK_FORM`] base-36 digits.
    fn encode(self, out: &mut String) {
        let at = |value: i16| u32::try_from(value + SHADOW_OFFSET).unwrap_or(0);
        let mut n =
            ((at(self.x) * 97 + at(self.y)) * 97 + u32::from(self.blur)) * 65 + at(self.spread);
        let mut digits = [UNSET; SHADOW_DARK_FORM];
        for digit in digits.iter_mut().rev() {
            *digit = char::from_digit(n % 36, 36).unwrap_or(UNSET);
            n /= 36;
        }
        out.extend(digits);
    }

    fn decode(text: &str, inset: bool) -> Option<Self> {
        if text.len() != SHADOW_DARK_FORM
            || !text
                .bytes()
                .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
        {
            return None;
        }
        let mut n = u32::from_str_radix(text, 36).ok()?;
        if n >= Self::VALUES {
            return None;
        }
        let spread = i16::try_from(n % 65).ok()? - SHADOW_OFFSET;
        n /= 65;
        let blur = u16::try_from(n % 97).ok()?;
        n /= 97;
        let y = i16::try_from(n % 97).ok()? - SHADOW_OFFSET;
        let x = i16::try_from(n / 97).ok()? - SHADOW_OFFSET;
        let geometry = Self {
            x,
            y,
            blur,
            spread,
            inset,
        };
        geometry.in_range().then_some(geometry)
    }
}

/// The shadow offset range in px, along x.
const SHADOW_X_MIN: i16 = -32;
const SHADOW_X_MAX: i16 = 32;
/// The shadow offset range in px, along y.
const SHADOW_Y_MIN: i16 = -32;
const SHADOW_Y_MAX: i16 = 64;
/// The largest blur in px.
const SHADOW_BLUR_MAX: u16 = 96;
/// The shadow spread range in px.
const SHADOW_SPREAD_MIN: i16 = -32;
const SHADOW_SPREAD_MAX: i16 = 32;
/// The largest alpha, in percent.
const SHADOW_ALPHA_MAX: u8 = 100;
/// Added to signed shadow lengths so they encode non-negative in the short form.
const SHADOW_OFFSET: i16 = 32;
/// How many characters one shadow layer takes in the short form.
const SHADOW_LAYER_FORM: usize = 2 + 2 + 2 + 2 + 6 + 2 + 6 + 2;
/// How many characters a layer's dark geometry takes after it: its four lengths packed in one
/// number.
const SHADOW_DARK_FORM: usize = 5;
/// The most characters one layer takes in a shadow with an inset layer or a dark geometry:
/// the character that says which, the layer, and its dark geometry.
const SHADOW_LAYER_MOST: usize = 1 + SHADOW_LAYER_FORM + SHADOW_DARK_FORM;

impl ShadowLayer {
    fn check(self, name: &str, out: &mut Vec<(String, String)>) {
        if !(SHADOW_X_MIN..=SHADOW_X_MAX).contains(&self.x) {
            out.push((
                name.to_owned(),
                format!("A shadow's x offset takes {SHADOW_X_MIN} to {SHADOW_X_MAX} px."),
            ));
        }
        if !(SHADOW_Y_MIN..=SHADOW_Y_MAX).contains(&self.y) {
            out.push((
                name.to_owned(),
                format!("A shadow's y offset takes {SHADOW_Y_MIN} to {SHADOW_Y_MAX} px."),
            ));
        }
        if self.blur > SHADOW_BLUR_MAX {
            out.push((
                name.to_owned(),
                format!("A shadow's blur takes 0 to {SHADOW_BLUR_MAX} px."),
            ));
        }
        if !(SHADOW_SPREAD_MIN..=SHADOW_SPREAD_MAX).contains(&self.spread) {
            out.push((
                name.to_owned(),
                format!("A shadow's spread takes {SHADOW_SPREAD_MIN} to {SHADOW_SPREAD_MAX} px."),
            ));
        }
        if self.light.1 > SHADOW_ALPHA_MAX || self.dark.1 > SHADOW_ALPHA_MAX {
            out.push((
                name.to_owned(),
                format!("A shadow's alpha takes 0 to {SHADOW_ALPHA_MAX}."),
            ));
        }
        if self.dark_at.is_some_and(|at| !at.in_range()) {
            out.push((name.to_owned(), DarkGeometry::rule()));
        }
    }

    /// The short form's character before the layer in a shadow that has an inset layer or a
    /// dark geometry: 1 for an inset layer, 2 for a dark geometry, 4 for an inset one.
    fn flags(self) -> u32 {
        u32::from(self.inset)
            | self
                .dark_at
                .map_or(0, |at| 2 | if at.inset { 4 } else { 0 })
    }

    /// The layer as CSS. A layer with a dark geometry is written as two: one at its own
    /// geometry in light mode's colour and clear in dark mode, one at its dark geometry clear
    /// in light mode, so `light-dark()` picks the geometry as it picks a colour, inverse
    /// surfaces included.
    fn css(self, out: &mut String) {
        fn px(value: i32, out: &mut String) {
            if value == 0 {
                out.push('0');
            } else {
                let _ = write!(out, "{value}px");
            }
        }
        fn shade((colour, alpha): (Rgb, u8), out: &mut String) {
            let _ = write!(out, "rgb({} {} {}/{alpha}%)", colour.r, colour.g, colour.b);
        }
        fn geometry(inset: bool, x: i16, y: i16, blur: u16, spread: i16, out: &mut String) {
            if inset {
                out.push_str("inset ");
            }
            px(i32::from(x), out);
            out.push(' ');
            px(i32::from(y), out);
            out.push(' ');
            px(i32::from(blur), out);
            if spread != 0 {
                out.push(' ');
                px(i32::from(spread), out);
            }
            out.push(' ');
        }
        geometry(self.inset, self.x, self.y, self.blur, self.spread, out);
        if let Some(at) = self.dark_at {
            out.push_str("light-dark(");
            shade(self.light, out);
            out.push_str(",transparent),");
            geometry(at.inset, at.x, at.y, at.blur, at.spread, out);
            out.push_str("light-dark(transparent,");
            shade(self.dark, out);
            out.push(')');
        } else if self.light == self.dark {
            shade(self.light, out);
        } else {
            out.push_str("light-dark(");
            shade(self.light, out);
            out.push(',');
            shade(self.dark, out);
            out.push(')');
        }
    }

    fn encode(self, out: &mut String) {
        let two = |n: u32, out: &mut String| {
            out.push(char::from_digit((n / 36) % 36, 36).unwrap_or(UNSET));
            out.push(char::from_digit(n % 36, 36).unwrap_or(UNSET));
        };
        two(u32::try_from(self.x + SHADOW_OFFSET).unwrap_or(0), out);
        two(u32::try_from(self.y + SHADOW_OFFSET).unwrap_or(0), out);
        two(u32::from(self.blur), out);
        two(u32::try_from(self.spread + SHADOW_OFFSET).unwrap_or(0), out);
        self.light.0.write_digits(out);
        two(u32::from(self.light.1), out);
        self.dark.0.write_digits(out);
        two(u32::from(self.dark.1), out);
        if let Some(at) = self.dark_at {
            at.encode(out);
        }
    }

    fn decode(text: &str) -> Option<Self> {
        if text.len() != SHADOW_LAYER_FORM {
            return None;
        }
        let b36 = |part: &str| -> Option<i32> {
            if !part
                .bytes()
                .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
            {
                return None;
            }
            i32::try_from(u32::from_str_radix(part, 36).ok()?).ok()
        };
        let hex = |part: &str| -> Option<Rgb> {
            if !part
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return None;
            }
            Some(Rgb::hex(u32::from_str_radix(part, 16).ok()?))
        };
        let x = i16::try_from(b36(&text[0..2])?).ok()? - SHADOW_OFFSET;
        let y = i16::try_from(b36(&text[2..4])?).ok()? - SHADOW_OFFSET;
        let blur = u16::try_from(b36(&text[4..6])?).ok()?;
        let spread = i16::try_from(b36(&text[6..8])?).ok()? - SHADOW_OFFSET;
        let light_rgb = hex(&text[8..14])?;
        let light_a = u8::try_from(b36(&text[14..16])?).ok()?;
        let dark_rgb = hex(&text[16..22])?;
        let dark_a = u8::try_from(b36(&text[22..24])?).ok()?;
        if !(SHADOW_X_MIN..=SHADOW_X_MAX).contains(&x)
            || !(SHADOW_Y_MIN..=SHADOW_Y_MAX).contains(&y)
            || blur > SHADOW_BLUR_MAX
            || !(SHADOW_SPREAD_MIN..=SHADOW_SPREAD_MAX).contains(&spread)
            || light_a > SHADOW_ALPHA_MAX
            || dark_a > SHADOW_ALPHA_MAX
        {
            return None;
        }
        Some(Self {
            x,
            y,
            blur,
            spread,
            light: (light_rgb, light_a),
            dark: (dark_rgb, dark_a),
            inset: false,
            dark_at: None,
        })
    }

    fn json(self) -> Value {
        let side = |(colour, alpha): (Rgb, u8)| {
            let mut map = Map::new();
            map.insert("colour".to_owned(), Value::String(colour.to_hex()));
            map.insert("alpha".to_owned(), Value::from(alpha));
            Value::Object(map)
        };
        let mut map = Map::new();
        map.insert("x".to_owned(), Value::from(self.x));
        map.insert("y".to_owned(), Value::from(self.y));
        map.insert("blur".to_owned(), Value::from(self.blur));
        map.insert("spread".to_owned(), Value::from(self.spread));
        map.insert("light".to_owned(), side(self.light));
        map.insert("dark".to_owned(), side(self.dark));
        if self.inset {
            map.insert("inset".to_owned(), Value::Bool(true));
        }
        if let Some(at) = self.dark_at {
            let mut geometry = Map::new();
            geometry.insert("x".to_owned(), Value::from(at.x));
            geometry.insert("y".to_owned(), Value::from(at.y));
            geometry.insert("blur".to_owned(), Value::from(at.blur));
            geometry.insert("spread".to_owned(), Value::from(at.spread));
            if at.inset {
                geometry.insert("inset".to_owned(), Value::Bool(true));
            }
            map.insert("dark-geometry".to_owned(), Value::Object(geometry));
        }
        Value::Object(map)
    }

    fn from_json(value: &Value, at: &str, errors: &mut Vec<(String, String)>) -> Option<Self> {
        let Value::Object(map) = value else {
            errors.push((
                at.to_owned(),
                "Give a shadow layer with x, y, blur, spread, light and dark.".to_owned(),
            ));
            return None;
        };
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "x" | "y" | "blur" | "spread" | "light" | "dark" | "inset" | "dark-geometry"
            ) {
                errors.push((
                    format!("{at}.{}", super::codec::clip(key)),
                    "This field is not part of a shadow layer.".to_owned(),
                ));
            }
        }
        let int = |key: &str| map.get(key).and_then(Value::as_i64);
        let x = int("x").and_then(|n| i16::try_from(n).ok());
        let y = int("y").and_then(|n| i16::try_from(n).ok());
        let blur = int("blur").and_then(|n| u16::try_from(n).ok());
        let spread = int("spread").and_then(|n| i16::try_from(n).ok());
        if !x.is_some_and(|v| (SHADOW_X_MIN..=SHADOW_X_MAX).contains(&v)) {
            errors.push((
                format!("{at}.x"),
                format!("A shadow's x offset takes {SHADOW_X_MIN} to {SHADOW_X_MAX} px."),
            ));
        }
        if !y.is_some_and(|v| (SHADOW_Y_MIN..=SHADOW_Y_MAX).contains(&v)) {
            errors.push((
                format!("{at}.y"),
                format!("A shadow's y offset takes {SHADOW_Y_MIN} to {SHADOW_Y_MAX} px."),
            ));
        }
        if !blur.is_some_and(|v| v <= SHADOW_BLUR_MAX) {
            errors.push((
                format!("{at}.blur"),
                format!("A shadow's blur takes 0 to {SHADOW_BLUR_MAX} px."),
            ));
        }
        if !spread.is_some_and(|v| (SHADOW_SPREAD_MIN..=SHADOW_SPREAD_MAX).contains(&v)) {
            errors.push((
                format!("{at}.spread"),
                format!("A shadow's spread takes {SHADOW_SPREAD_MIN} to {SHADOW_SPREAD_MAX} px."),
            ));
        }
        let mut parse_side = |key: &str| -> Option<(Rgb, u8)> {
            let side_at = format!("{at}.{key}");
            let Some(Value::Object(obj)) = map.get(key) else {
                errors.push((
                    side_at,
                    "Give a colour and an alpha from 0 to 100.".to_owned(),
                ));
                return None;
            };
            for field in obj.keys() {
                if !matches!(field.as_str(), "colour" | "alpha") {
                    errors.push((
                        format!("{side_at}.{}", super::codec::clip(field)),
                        "This field is not part of a shadow colour.".to_owned(),
                    ));
                }
            }
            let colour = match obj.get("colour").and_then(Value::as_str) {
                Some(text) => match Rgb::parse(text) {
                    Ok(c) => Some(c),
                    Err(why) => {
                        errors.push((format!("{side_at}.colour"), why.to_string()));
                        None
                    }
                },
                None => {
                    errors.push((
                        format!("{side_at}.colour"),
                        "Give a hex colour such as #000000.".to_owned(),
                    ));
                    None
                }
            };
            let alpha = obj
                .get("alpha")
                .and_then(Value::as_u64)
                .and_then(|n| u8::try_from(n).ok())
                .filter(|n| *n <= SHADOW_ALPHA_MAX);
            if alpha.is_none() {
                errors.push((
                    format!("{side_at}.alpha"),
                    format!("A shadow's alpha takes 0 to {SHADOW_ALPHA_MAX}."),
                ));
            }
            Some((colour?, alpha?))
        };
        let light = parse_side("light");
        let dark = parse_side("dark");
        let inset = match map.get("inset") {
            None => Some(false),
            Some(Value::Bool(inset)) => Some(*inset),
            Some(_) => {
                errors.push((format!("{at}.inset"), "Give true or false.".to_owned()));
                None
            }
        };
        let dark_at = match map.get("dark-geometry") {
            None => Some(None),
            Some(value) => {
                DarkGeometry::from_json(value, &format!("{at}.dark-geometry"), errors).map(Some)
            }
        };
        let (
            Some(x),
            Some(y),
            Some(blur),
            Some(spread),
            Some(light),
            Some(dark),
            Some(inset),
            Some(dark_at),
        ) = (x, y, blur, spread, light, dark, inset, dark_at)
        else {
            return None;
        };
        if !(SHADOW_X_MIN..=SHADOW_X_MAX).contains(&x)
            || !(SHADOW_Y_MIN..=SHADOW_Y_MAX).contains(&y)
            || blur > SHADOW_BLUR_MAX
            || !(SHADOW_SPREAD_MIN..=SHADOW_SPREAD_MAX).contains(&spread)
        {
            return None;
        }
        Some(Self {
            x,
            y,
            blur,
            spread,
            light,
            dark,
            inset,
            dark_at,
        })
    }

    fn rust(self, out: &mut String) {
        let _ = write!(
            out,
            ".{}({}, {}, {}, {}, (rgb(0x{:06x}), {}), (rgb(0x{:06x}), {}))",
            if self.inset { "inset_layer" } else { "layer" },
            self.x,
            self.y,
            self.blur,
            self.spread,
            self.light.0.to_u32(),
            self.light.1,
            self.dark.0.to_u32(),
            self.dark.1
        );
        if let Some(at) = self.dark_at {
            let _ = write!(
                out,
                ".{}({}, {}, {}, {})",
                if at.inset {
                    "dark_inset_geometry"
                } else {
                    "dark_geometry"
                },
                at.x,
                at.y,
                at.blur,
                at.spread
            );
        }
    }
}

impl DarkGeometry {
    fn from_json(value: &Value, at: &str, errors: &mut Vec<(String, String)>) -> Option<Self> {
        let Value::Object(map) = value else {
            errors.push((
                at.to_owned(),
                "Give the dark geometry's x, y, blur and spread, and inset if it is.".to_owned(),
            ));
            return None;
        };
        for key in map.keys() {
            if !matches!(key.as_str(), "x" | "y" | "blur" | "spread" | "inset") {
                errors.push((
                    format!("{at}.{}", super::codec::clip(key)),
                    "This field is not part of a shadow's dark geometry.".to_owned(),
                ));
            }
        }
        let int = |key: &str| map.get(key).and_then(Value::as_i64);
        let lengths = (
            int("x").and_then(|n| i16::try_from(n).ok()),
            int("y").and_then(|n| i16::try_from(n).ok()),
            int("blur").and_then(|n| u16::try_from(n).ok()),
            int("spread").and_then(|n| i16::try_from(n).ok()),
        );
        let inset = match map.get("inset") {
            None => false,
            Some(Value::Bool(inset)) => *inset,
            Some(_) => {
                errors.push((format!("{at}.inset"), "Give true or false.".to_owned()));
                return None;
            }
        };
        let (Some(x), Some(y), Some(blur), Some(spread)) = lengths else {
            errors.push((at.to_owned(), Self::rule()));
            return None;
        };
        let geometry = Self {
            x,
            y,
            blur,
            spread,
            inset,
        };
        if !geometry.in_range() {
            errors.push((at.to_owned(), Self::rule()));
            return None;
        }
        Some(geometry)
    }

    /// What a dark geometry out of range is refused with.
    fn rule() -> String {
        format!(
            "A shadow's dark geometry takes x {SHADOW_X_MIN} to {SHADOW_X_MAX}, y {SHADOW_Y_MIN} \
             to {SHADOW_Y_MAX}, blur 0 to {SHADOW_BLUR_MAX} and spread {SHADOW_SPREAD_MIN} to \
             {SHADOW_SPREAD_MAX} px."
        )
    }
}

/// A typed box shadow of up to two layers, with its colour and alpha (0 to 100) in light and
/// dark mode.
///
/// ```
/// use navree_ui::theme::{Rgb, Shadow};
///
/// let card = Shadow::new()
///     .layer(0, 1, 2, 0, (Rgb::BLACK, 6), (Rgb::BLACK, 35))
///     .layer(0, 4, 12, -2, (Rgb::BLACK, 8), (Rgb::BLACK, 45));
/// assert!(!card.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Shadow {
    layers: [Option<ShadowLayer>; 2],
    overflow: bool,
    /// Whether a dark geometry was given before any layer, so has no layer to belong to.
    stray: bool,
}

impl Shadow {
    /// No layers: leaves the shadow unset.
    pub const fn new() -> Self {
        Self {
            layers: [None, None],
            overflow: false,
            stray: false,
        }
    }

    /// Adds a shadow layer (up to two). `x` takes -32 to 32 px, `y` takes -32 to 64 px,
    /// `blur` takes 0 to 96 px, `spread` takes -32 to 32 px, and each alpha takes 0 to 100.
    pub const fn layer(
        self,
        x: i16,
        y: i16,
        blur: u16,
        spread: i16,
        light: (Rgb, u8),
        dark: (Rgb, u8),
    ) -> Self {
        let layer = ShadowLayer {
            x,
            y,
            blur,
            spread,
            light,
            dark,
            inset: false,
            dark_at: None,
        };
        self.push(layer)
    }

    /// Adds a layer drawn inside the part's edge (`inset`), as [`layer`](Self::layer) takes
    /// it: a highlight along a card's top edge.
    pub const fn inset_layer(
        self,
        x: i16,
        y: i16,
        blur: u16,
        spread: i16,
        light: (Rgb, u8),
        dark: (Rgb, u8),
    ) -> Self {
        let layer = ShadowLayer {
            x,
            y,
            blur,
            spread,
            light,
            dark,
            inset: true,
            dark_at: None,
        };
        self.push(layer)
    }

    /// Gives the layer added last a geometry of its own in dark mode, outside the part's
    /// edge: its dark colour is drawn there, and its light colour at its own geometry. Each
    /// value takes the range [`layer`](Self::layer) gives it. Without it, both modes share
    /// the layer's geometry.
    ///
    /// ```
    /// use navree_ui::theme::{Rgb, Shadow};
    ///
    /// // In light mode two soft layers under the card; in dark mode a faint highlight inside
    /// // its top edge and one deeper layer under it.
    /// let card = Shadow::new()
    ///     .layer(0, 1, 2, 0, (Rgb::hex(0x0f0d15), 4), (Rgb::WHITE, 3))
    ///     .dark_inset_geometry(0, 1, 0, 0)
    ///     .layer(0, 2, 8, -2, (Rgb::hex(0x0f0d15), 7), (Rgb::BLACK, 30))
    ///     .dark_geometry(0, 1, 2, 0);
    /// assert!(!card.is_empty());
    /// ```
    pub const fn dark_geometry(self, x: i16, y: i16, blur: u16, spread: i16) -> Self {
        self.dark_at(DarkGeometry {
            x,
            y,
            blur,
            spread,
            inset: false,
        })
    }

    /// Gives the layer added last a geometry of its own in dark mode, inside the part's edge,
    /// as [`dark_geometry`](Self::dark_geometry) does outside it.
    pub const fn dark_inset_geometry(self, x: i16, y: i16, blur: u16, spread: i16) -> Self {
        self.dark_at(DarkGeometry {
            x,
            y,
            blur,
            spread,
            inset: true,
        })
    }

    const fn dark_at(mut self, at: DarkGeometry) -> Self {
        if let Some(layer) = &mut self.layers[1] {
            layer.dark_at = Some(at);
        } else if let Some(layer) = &mut self.layers[0] {
            layer.dark_at = Some(at);
        } else {
            self.stray = true;
        }
        self
    }

    const fn push(mut self, layer: ShadowLayer) -> Self {
        if self.layers[0].is_none() {
            self.layers[0] = Some(layer);
        } else if self.layers[1].is_none() {
            self.layers[1] = Some(layer);
        } else {
            self.overflow = true;
        }
        self
    }

    /// Whether no layer has been added.
    pub fn is_empty(&self) -> bool {
        self.layers[0].is_none() && !self.overflow && !self.stray
    }

    fn count(&self) -> usize {
        usize::from(self.layers[0].is_some()) + usize::from(self.layers[1].is_some())
    }

    fn check(&self, name: &str, out: &mut Vec<(String, String)>) {
        if self.overflow {
            out.push((
                name.to_owned(),
                "A shadow takes at most two layers.".to_owned(),
            ));
        }
        if self.stray {
            out.push((
                name.to_owned(),
                "A dark geometry follows the layer it belongs to.".to_owned(),
            ));
        }
        for layer in self.layers.into_iter().flatten() {
            layer.check(name, out);
        }
    }

    fn css(&self, out: &mut String) {
        for (at, layer) in self.layers.into_iter().flatten().enumerate() {
            if at > 0 {
                out.push(',');
            }
            layer.css(out);
        }
    }

    /// The layer count, then the layers. A shadow with an inset layer or a dark geometry
    /// counts `3` or `4` for one or two layers, and puts each layer's [flags](ShadowLayer::flags)
    /// before it, so a shadow without either writes what it wrote before.
    fn encode(&self, out: &mut String) {
        let more = self
            .layers
            .into_iter()
            .flatten()
            .any(|layer| layer.flags() != 0);
        out.push(match (more, self.count() == 2) {
            (false, false) => '1',
            (false, true) => '2',
            (true, false) => '3',
            (true, true) => '4',
        });
        for layer in self.layers.into_iter().flatten() {
            if more {
                out.push(char::from_digit(layer.flags(), 36).unwrap_or(UNSET));
            }
            layer.encode(out);
        }
    }

    fn json(&self) -> Value {
        Value::Array(
            self.layers
                .into_iter()
                .flatten()
                .map(ShadowLayer::json)
                .collect(),
        )
    }

    fn from_json(value: &Value, at: &str, errors: &mut Vec<(String, String)>) -> Self {
        let Value::Array(items) = value else {
            errors.push((at.to_owned(), ThemeFieldKind::Shadow.rule()));
            return Self::new();
        };
        if items.is_empty() || items.len() > 2 {
            errors.push((
                at.to_owned(),
                "A shadow takes one or two layers.".to_owned(),
            ));
            return Self::new();
        }
        let mut shadow = Self::new();
        for (i, item) in items.iter().enumerate() {
            if let Some(layer) = ShadowLayer::from_json(item, &format!("{at}[{i}]"), errors) {
                shadow.layers[i] = Some(layer);
            }
        }
        shadow
    }

    fn rust(&self, out: &mut String) {
        out.push_str("Shadow::new()");
        for layer in self.layers.into_iter().flatten() {
            layer.rust(out);
        }
    }
}

/// Custom shadows for raised controls, floating overlays and raised cards. Any shadow set
/// here writes `--shadow-raised`, `--shadow-floating` or `--shadow-card`, overriding what
/// [`Elevation::Soft`] would write for that slot.
///
/// ```
/// use navree_ui::theme::{Rgb, Shadow, Shadows};
///
/// let shadows = Shadows::new()
///     .raised(Shadow::new().layer(0, 1, 2, 0, (Rgb::BLACK, 8), (Rgb::BLACK, 40)))
///     .card(Shadow::new().layer(0, 2, 6, 0, (Rgb::BLACK, 6), (Rgb::BLACK, 36)));
/// assert!(!shadows.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Shadows {
    raised: Shadow,
    floating: Shadow,
    card: Shadow,
    scrim: Option<((Rgb, u8), (Rgb, u8))>,
}

/// Short-form length of a scrim entry: 6 hex + 2 base-36 alpha for each mode.
const SCRIM_FORM: usize = 16;

/// Short-form key for the backdrop scrim inside `-w`.
const SCRIM_KEY: char = 'd';

/// Each shadow slot: its custom property name, its short-form key and its builder method.
const SHADOW_TABLE: [(&str, char, &str); 3] = [
    ("shadow-raised", 'a', "raised"),
    ("shadow-floating", 'b', "floating"),
    ("shadow-card", 'c', "card"),
];

impl Shadows {
    /// No custom shadows.
    pub const fn new() -> Self {
        Self {
            raised: Shadow::new(),
            floating: Shadow::new(),
            card: Shadow::new(),
            scrim: None,
        }
    }

    /// The shadow under raised controls (`--shadow-raised`).
    pub const fn raised(mut self, shadow: Shadow) -> Self {
        self.raised = shadow;
        self
    }

    /// The shadow under floating overlays and floating toasts (`--shadow-floating`).
    pub const fn floating(mut self, shadow: Shadow) -> Self {
        self.floating = shadow;
        self
    }

    /// The shadow under raised cards, stats, fact cards and table containers
    /// (`--shadow-card`). Without it: `--shadow-raised`.
    pub const fn card(mut self, shadow: Shadow) -> Self {
        self.card = shadow;
        self
    }

    /// The backdrop scrim behind modal dialogs and sheets (`--scrim`).
    /// Each mode takes an [`Rgb`] colour and an opacity percentage from 0 to 100.
    pub const fn scrim(mut self, light: (Rgb, u8), dark: (Rgb, u8)) -> Self {
        self.scrim = Some((light, dark));
        self
    }

    /// The longest short-form segment this group can write (`-w...`).
    pub(crate) const FORM_MOST: usize = 2 + 3 * (2 + 2 * SHADOW_LAYER_MOST) + (1 + SCRIM_FORM);

    /// Whether any box-shadow slot is set.
    fn has_shadows(&self) -> bool {
        !self.raised.is_empty() || !self.floating.is_empty() || !self.card.is_empty()
    }

    /// Whether no shadow or scrim is set.
    pub fn is_empty(&self) -> bool {
        !self.has_shadows() && self.scrim.is_none()
    }

    fn slot(&self, at: usize) -> &Shadow {
        match at {
            0 => &self.raised,
            1 => &self.floating,
            _ => &self.card,
        }
    }

    fn slot_mut(&mut self, at: usize) -> &mut Shadow {
        match at {
            0 => &mut self.raised,
            1 => &mut self.floating,
            _ => &mut self.card,
        }
    }

    fn errors(&self, out: &mut Vec<(String, String)>) {
        for (at, (name, _, _)) in SHADOW_TABLE.iter().enumerate() {
            self.slot(at).check(name, out);
        }
        if let Some(((_, la), (_, da))) = self.scrim
            && (la > SHADOW_ALPHA_MAX || da > SHADOW_ALPHA_MAX)
        {
            out.push((
                "scrim".to_owned(),
                format!("A scrim's alpha takes 0 to {SHADOW_ALPHA_MAX}."),
            ));
        }
    }

    fn css(&self, out: &mut String) {
        for (at, (name, _, _)) in SHADOW_TABLE.iter().enumerate() {
            let shadow = self.slot(at);
            if !shadow.is_empty() {
                let _ = write!(out, ";--{name}:");
                shadow.css(out);
            }
        }
        if let Some((light, dark)) = self.scrim {
            out.push_str(";--scrim:");
            if light == dark {
                let _ = write!(
                    out,
                    "rgb({} {} {}/{}%)",
                    light.0.r, light.0.g, light.0.b, light.1
                );
            } else {
                let _ = write!(
                    out,
                    "light-dark(rgb({} {} {}/{}%),rgb({} {} {}/{}%))",
                    light.0.r, light.0.g, light.0.b, light.1, dark.0.r, dark.0.g, dark.0.b, dark.1
                );
            }
        }
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = SHADOW_TABLE
            .iter()
            .enumerate()
            .filter(|(at, _)| !self.slot(*at).is_empty())
            .map(|(_, (name, _, _))| (*name).to_owned())
            .collect();
        if self.scrim.is_some() {
            names.push("scrim".to_owned());
        }
        names
    }

    fn form(&self, out: &mut String) {
        if self.is_empty() {
            return;
        }
        out.push_str("-w");
        for (at, (_, key, _)) in SHADOW_TABLE.iter().enumerate() {
            let shadow = self.slot(at);
            if !shadow.is_empty() {
                out.push(*key);
                shadow.encode(out);
            }
        }
        if let Some((light, dark)) = self.scrim {
            let two = |n: u32, out: &mut String| {
                out.push(char::from_digit((n / 36) % 36, 36).unwrap_or(UNSET));
                out.push(char::from_digit(n % 36, 36).unwrap_or(UNSET));
            };
            out.push(SCRIM_KEY);
            light.0.write_digits(out);
            two(u32::from(light.1), out);
            dark.0.write_digits(out);
            two(u32::from(dark.1), out);
        }
    }

    fn read_form(&mut self, text: &str) -> Option<()> {
        if text.is_empty() || !self.is_empty() {
            return None;
        }
        let mut rest = text;
        let mut last = None;
        while let Some(key) = rest.chars().next() {
            if last.is_some_and(|last| key <= last) {
                return None;
            }
            last = Some(key);
            rest = &rest[key.len_utf8()..];
            if key == SCRIM_KEY {
                let piece = rest.get(..SCRIM_FORM)?;
                rest = &rest[SCRIM_FORM..];
                let hex = |part: &str| -> Option<Rgb> {
                    if !part
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    {
                        return None;
                    }
                    Some(Rgb::hex(u32::from_str_radix(part, 16).ok()?))
                };
                let b36 = |part: &str| -> Option<u8> {
                    if !part
                        .bytes()
                        .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
                    {
                        return None;
                    }
                    u8::try_from(u32::from_str_radix(part, 36).ok()?).ok()
                };
                let lr = hex(&piece[0..6])?;
                let la = b36(&piece[6..8])?;
                let dr = hex(&piece[8..14])?;
                let da = b36(&piece[14..16])?;
                if la > SHADOW_ALPHA_MAX || da > SHADOW_ALPHA_MAX {
                    return None;
                }
                self.scrim = Some(((lr, la), (dr, da)));
                continue;
            }
            let at = SHADOW_TABLE.iter().position(|(_, k, _)| *k == key)?;
            let (count, more) = match rest.chars().next()? {
                '1' => (1, false),
                '2' => (2, false),
                '3' => (1, true),
                '4' => (2, true),
                _ => return None,
            };
            rest = &rest[1..];
            let mut shadow = Shadow::new();
            for i in 0..count {
                let flags = if more {
                    let flags = rest.get(..1)?;
                    rest = &rest[1..];
                    match flags {
                        "0" => 0,
                        "1" => 1,
                        "2" => 2,
                        "3" => 3,
                        "6" => 6,
                        "7" => 7,
                        _ => return None,
                    }
                } else {
                    0
                };
                let piece = rest.get(..SHADOW_LAYER_FORM)?;
                rest = &rest[SHADOW_LAYER_FORM..];
                let mut layer = ShadowLayer::decode(piece)?;
                layer.inset = flags & 1 != 0;
                if flags & 2 != 0 {
                    let piece = rest.get(..SHADOW_DARK_FORM)?;
                    rest = &rest[SHADOW_DARK_FORM..];
                    layer.dark_at = Some(DarkGeometry::decode(piece, flags & 4 != 0)?);
                }
                shadow.layers[i] = Some(layer);
            }
            // A shadow counted as having an inset layer or a dark geometry has one: one
            // spelling for each shadow.
            if more && shadow.layers.into_iter().flatten().all(|l| l.flags() == 0) {
                return None;
            }
            *self.slot_mut(at) = shadow;
        }
        Some(())
    }

    fn json(&self, map: &mut Map<String, Value>) {
        for (at, (name, _, _)) in SHADOW_TABLE.iter().enumerate() {
            let shadow = self.slot(at);
            if !shadow.is_empty() {
                map.insert((*name).to_owned(), shadow.json());
            }
        }
        if let Some((light, dark)) = self.scrim {
            let side = |(colour, alpha): (Rgb, u8)| {
                let mut obj = Map::new();
                obj.insert("colour".to_owned(), Value::String(colour.to_hex()));
                obj.insert("alpha".to_owned(), Value::from(alpha));
                Value::Object(obj)
            };
            let mut obj = Map::new();
            obj.insert("light".to_owned(), side(light));
            obj.insert("dark".to_owned(), side(dark));
            map.insert("scrim".to_owned(), Value::Object(obj));
        }
    }

    fn parse_json_field(
        &mut self,
        name: &str,
        value: &Value,
        errors: &mut Vec<(String, String)>,
    ) -> bool {
        if name == "scrim" {
            let at = "shape.scrim";
            let Value::Object(map) = value else {
                errors.push((at.to_owned(), ThemeFieldKind::Scrim.rule()));
                return true;
            };
            for key in map.keys() {
                if !matches!(key.as_str(), "light" | "dark") {
                    errors.push((
                        format!("{at}.{}", super::codec::clip(key)),
                        "This field is not part of a scrim.".to_owned(),
                    ));
                }
            }
            let mut parse_side = |key: &str| -> Option<(Rgb, u8)> {
                let side_at = format!("{at}.{key}");
                let Some(Value::Object(obj)) = map.get(key) else {
                    errors.push((
                        side_at,
                        "Give a colour and an alpha from 0 to 100.".to_owned(),
                    ));
                    return None;
                };
                for field in obj.keys() {
                    if !matches!(field.as_str(), "colour" | "alpha") {
                        errors.push((
                            format!("{side_at}.{}", super::codec::clip(field)),
                            "This field is not part of a scrim colour.".to_owned(),
                        ));
                    }
                }
                let colour = match obj.get("colour").and_then(Value::as_str) {
                    Some(text) => match Rgb::parse(text) {
                        Ok(c) => Some(c),
                        Err(why) => {
                            errors.push((format!("{side_at}.colour"), why.to_string()));
                            None
                        }
                    },
                    None => {
                        errors.push((
                            format!("{side_at}.colour"),
                            "Give a hex colour such as #000000.".to_owned(),
                        ));
                        None
                    }
                };
                let alpha = obj
                    .get("alpha")
                    .and_then(Value::as_u64)
                    .and_then(|n| u8::try_from(n).ok())
                    .filter(|n| *n <= SHADOW_ALPHA_MAX);
                if alpha.is_none() {
                    errors.push((
                        format!("{side_at}.alpha"),
                        format!("A scrim's alpha takes 0 to {SHADOW_ALPHA_MAX}."),
                    ));
                }
                Some((colour?, alpha?))
            };
            let light = parse_side("light");
            let dark = parse_side("dark");
            if let (Some(light), Some(dark)) = (light, dark) {
                self.scrim = Some((light, dark));
            }
            return true;
        }
        let Some(at) = SHADOW_TABLE.iter().position(|(n, _, _)| *n == name) else {
            return false;
        };
        let at_name = format!("shape.{name}");
        *self.slot_mut(at) = Shadow::from_json(value, &at_name, errors);
        true
    }

    fn rust(&self, out: &mut String) {
        if self.is_empty() {
            return;
        }
        out.push_str("\n        .shadows(\n            Shadows::new()");
        for (at, (_, _, method)) in SHADOW_TABLE.iter().enumerate() {
            let shadow = self.slot(at);
            if !shadow.is_empty() {
                let _ = write!(out, "\n                .{method}(");
                shadow.rust(out);
                out.push(')');
            }
        }
        if let Some((light, dark)) = self.scrim {
            let _ = write!(
                out,
                "\n                .scrim((rgb(0x{:06x}), {}), (rgb(0x{:06x}), {}))",
                light.0.to_u32(),
                light.1,
                dark.0.to_u32(),
                dark.1
            );
        }
        out.push_str(",\n        )");
    }
}

/// How keyboard focus is drawn on buttons and other interactive controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ButtonFocusLook {
    /// A solid 2 px outline offset from the control, as the toolkit draws.
    #[default]
    Outline,
    /// A box-shadow ring separated from the control by the surface colour behind it.
    Ring,
    /// A soft tinted halo around the control.
    Halo,
}

/// How focus is drawn on inputs, text areas, selects and other form fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FieldFocusLook {
    /// A solid 2 px outline over the border, as the toolkit draws.
    #[default]
    Outline,
    /// A box-shadow ring separated from the field by the surface colour behind it.
    Ring,
    /// A tinted border (`--field-focus-line`) and a soft halo (`--focus-halo`), or
    /// `--invalid-ring` when the field is invalid.
    Halo,
}

/// Whether cards, stats, fact cards and table containers sit flat or carry `--shadow-card`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CardLook {
    /// Flat with a border, as the toolkit draws.
    #[default]
    Flat,
    /// Raised with `--shadow-card` (falling back to `--shadow-raised`).
    Raised,
}

/// Whether toasts sit flat or carry `--shadow-floating`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ToastLook {
    /// Flat with a border, as the toolkit draws.
    #[default]
    Flat,
    /// Floating with `--shadow-floating`.
    Floating,
}

/// How a toast's action is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ToastActionLook {
    /// A compact bordered button, as the toolkit draws.
    #[default]
    Button,
    /// A plain text link in `--link` with no border or box.
    Link,
}

/// How an empty or state block is framed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EmptyLook {
    /// A dashed border, as the toolkit draws.
    #[default]
    Dashed,
    /// No border.
    Plain,
}

/// Whether a sidebar group's label carries a line after its words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GroupLabelLook {
    /// Text alone, as the toolkit draws.
    #[default]
    Plain,
    /// A solid horizontal rule (`--nav-rule`) after the label.
    Rule,
    /// A dotted horizontal rule (`--nav-rule`, `--sidebar-rule-dot`, `--sidebar-rule-gap`)
    /// after the label.
    Dotted,
}

/// How a sidebar link's count is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SidebarCountLook {
    /// Plain monospace text, as the toolkit draws.
    #[default]
    Text,
    /// A filled chip (`--nav-count`, `--nav-count-fg`, `--sidebar-count-h`, `--radius-count`).
    Chip,
}

/// Whether the current sidebar link carries a raised shadow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NavCurrentLook {
    /// Carries `--shadow-raised` when the theme sets one, as the toolkit draws.
    #[default]
    Raised,
    /// Flat: no shadow even when the theme sets `--shadow-raised`.
    Flat,
}

/// How a fact card's label is cased.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FactLabelLook {
    /// Upper case, as the toolkit draws.
    #[default]
    Upper,
    /// As written, with no case transform.
    AsWritten,
}

/// Discrete style choices across the toolkit's parts. Every choice defaults to what the
/// toolkit already draws, and only non-default choices write CSS custom properties.
///
/// ```
/// use navree_ui::theme::{
///     ButtonFocusLook, CardLook, EmptyLook, FieldFocusLook, GroupLabelLook, Looks,
///     SidebarCountLook, ToastActionLook, ToastLook,
/// };
///
/// let looks = Looks::new()
///     .button_focus(ButtonFocusLook::Ring)
///     .field_focus(FieldFocusLook::Halo)
///     .cards(CardLook::Raised)
///     .toast(ToastLook::Floating)
///     .toast_action(ToastActionLook::Link)
///     .empty(EmptyLook::Plain)
///     .group_label(GroupLabelLook::Dotted)
///     .sidebar_count(SidebarCountLook::Chip);
/// assert!(!looks.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Looks {
    button_focus: ButtonFocusLook,
    field_focus: FieldFocusLook,
    cards: CardLook,
    toast: ToastLook,
    toast_action: ToastActionLook,
    empty: EmptyLook,
    group_label: GroupLabelLook,
    sidebar_count: SidebarCountLook,
    nav_current: NavCurrentLook,
    fact_label: FactLabelLook,
}

/// The number of discrete looks on [`Looks`].
const LOOK_COUNT: usize = 10;

/// Each look: its name in a stored theme, its letter in the short form, and its choices as a
/// stored theme writes them, the toolkit's own first. A choice's place is its letter in the
/// short form (`a` for the first, never written), and the variant's place in its enum.
const LOOK_TABLE: [(&str, char, &[&str]); LOOK_COUNT] = [
    ("look-button-focus", 'a', &["outline", "ring", "halo"]),
    ("look-field-focus", 'b', &["outline", "ring", "halo"]),
    ("look-cards", 'c', &["flat", "raised"]),
    ("look-toast", 'd', &["flat", "floating"]),
    ("look-toast-action", 'e', &["button", "link"]),
    ("look-empty", 'f', &["dashed", "plain"]),
    ("look-group-label", 'g', &["plain", "rule", "dotted"]),
    ("look-sidebar-count", 'h', &["text", "chip"]),
    ("look-nav-current", 'i', &["raised", "flat"]),
    ("look-fact-label", 'j', &["upper", "as-written"]),
];

impl Looks {
    /// Every look at the toolkit's default.
    pub const fn new() -> Self {
        Self {
            button_focus: ButtonFocusLook::Outline,
            field_focus: FieldFocusLook::Outline,
            cards: CardLook::Flat,
            toast: ToastLook::Flat,
            toast_action: ToastActionLook::Button,
            empty: EmptyLook::Dashed,
            group_label: GroupLabelLook::Plain,
            sidebar_count: SidebarCountLook::Text,
            nav_current: NavCurrentLook::Raised,
            fact_label: FactLabelLook::Upper,
        }
    }

    /// Keyboard focus on buttons and interactive controls.
    pub const fn button_focus(mut self, look: ButtonFocusLook) -> Self {
        self.button_focus = look;
        self
    }

    /// Focus on inputs, text areas, selects and other form fields.
    pub const fn field_focus(mut self, look: FieldFocusLook) -> Self {
        self.field_focus = look;
        self
    }

    /// Whether cards, stats, fact cards and table containers carry `--shadow-card`.
    pub const fn cards(mut self, look: CardLook) -> Self {
        self.cards = look;
        self
    }

    /// Whether toasts carry `--shadow-floating`.
    pub const fn toast(mut self, look: ToastLook) -> Self {
        self.toast = look;
        self
    }

    /// Whether a toast's action is drawn as a button or a link.
    pub const fn toast_action(mut self, look: ToastActionLook) -> Self {
        self.toast_action = look;
        self
    }

    /// Whether empty and state blocks carry a dashed border.
    pub const fn empty(mut self, look: EmptyLook) -> Self {
        self.empty = look;
        self
    }

    /// Whether a sidebar group label carries a solid or dotted rule after its text.
    pub const fn group_label(mut self, look: GroupLabelLook) -> Self {
        self.group_label = look;
        self
    }

    /// Whether a sidebar link's count is drawn as text or a filled chip.
    pub const fn sidebar_count(mut self, look: SidebarCountLook) -> Self {
        self.sidebar_count = look;
        self
    }

    /// Whether the current sidebar link carries a raised shadow.
    pub const fn nav_current(mut self, look: NavCurrentLook) -> Self {
        self.nav_current = look;
        self
    }

    /// Whether a fact card's label is upper-cased or left as written.
    pub const fn fact_label(mut self, look: FactLabelLook) -> Self {
        self.fact_label = look;
        self
    }

    /// The longest short-form segment this group can write (`-l...`).
    pub(crate) const FORM_MOST: usize = 2 + LOOK_COUNT * 2;

    /// Whether every look is at its default.
    pub fn is_empty(&self) -> bool {
        *self == Self::new()
    }

    fn css(&self, out: &mut String) {
        match self.button_focus {
            ButtonFocusLook::Outline => {}
            ButtonFocusLook::Ring => {
                out.push_str(";--btn-focus-outline:none;--btn-focus-shadow:0 0 0 var(--focus-ring-gap,2px) var(--card,var(--ink-1)),0 0 0 calc(var(--focus-ring-gap,2px) + var(--focus-ring-w,2px)) var(--ring)");
            }
            ButtonFocusLook::Halo => {
                out.push_str(";--btn-focus-outline:none;--btn-focus-shadow:0 0 0 var(--focus-halo-w,3px) var(--focus-halo,color-mix(in oklab,var(--ring) 25%,transparent))");
            }
        }
        match self.field_focus {
            FieldFocusLook::Outline => {}
            FieldFocusLook::Ring => {
                out.push_str(";--field-focus-outline:none;--field-focus-border:var(--line-2);--field-focus-shadow:0 0 0 var(--focus-ring-gap,2px) var(--card,var(--ink-1)),0 0 0 calc(var(--focus-ring-gap,2px) + var(--focus-ring-w,2px)) var(--ring);--field-invalid-focus-shadow:0 0 0 var(--focus-ring-gap,2px) var(--card,var(--ink-1)),0 0 0 calc(var(--focus-ring-gap,2px) + var(--focus-ring-w,2px)) var(--invalid-ring,var(--invalid-line,var(--danger)))");
            }
            FieldFocusLook::Halo => {
                out.push_str(";--field-focus-outline:none;--field-focus-border:var(--ring);--field-focus-shadow:0 0 0 var(--focus-halo-w,3px) var(--focus-halo,color-mix(in oklab,var(--ring) 25%,transparent));--field-invalid-focus-shadow:0 0 0 var(--focus-halo-w,3px) var(--invalid-ring,color-mix(in oklab,var(--invalid-line,var(--danger)) 25%,transparent))");
            }
        }
        if self.cards == CardLook::Raised {
            out.push_str(";--card-shadow:var(--shadow-card,var(--shadow-raised))");
        }
        if self.toast == ToastLook::Floating {
            out.push_str(";--toast-shadow:var(--shadow-floating)");
        }
        if self.toast_action == ToastActionLook::Link {
            out.push_str(";--toast-action-h:auto;--toast-action-px:0;--toast-action-bw:0;--toast-action-fg:var(--link,var(--fg));--toast-action-hover-bg:transparent;--toast-action-hover-dec:underline;--toast-action-size:inherit;--toast-action-weight:inherit;--toast-action-line:inherit");
        }
        if self.empty == EmptyLook::Plain {
            out.push_str(";--empty-border:0");
        }
        match self.group_label {
            GroupLabelLook::Plain => {}
            GroupLabelLook::Rule => {
                out.push_str(";--nav-rule-content:\"\";--nav-rule-gap:.5rem");
            }
            GroupLabelLook::Dotted => {
                out.push_str(";--nav-rule-content:\"\";--nav-rule-gap:.5rem;--nav-rule-h:var(--sidebar-rule-dot,1px);--nav-rule-bg:repeating-linear-gradient(to right,var(--nav-rule,var(--line-2)) 0 var(--sidebar-rule-dot,1px),transparent var(--sidebar-rule-dot,1px) calc(var(--sidebar-rule-dot,1px) + var(--sidebar-rule-gap,4px)))");
            }
        }
        if self.sidebar_count == SidebarCountLook::Chip {
            out.push_str(";--nav-count-display:inline-flex;--nav-count-h:var(--sidebar-count-h,1rem);--nav-count-px:.375rem;--nav-count-radius:var(--radius-count,var(--radius));--nav-count-bg:var(--nav-count,var(--ink-3))");
        }
        if self.nav_current == NavCurrentLook::Flat {
            out.push_str(";--nav-current-shadow:none");
        }
        if self.fact_label == FactLabelLook::AsWritten {
            out.push_str(";--fact-label-case:none");
        }
    }

    fn names(&self) -> Vec<String> {
        let mut out: Vec<&'static str> = Vec::new();
        if self.button_focus != ButtonFocusLook::Outline {
            out.extend(["btn-focus-outline", "btn-focus-shadow"]);
        }
        if self.field_focus != FieldFocusLook::Outline {
            out.extend([
                "field-focus-outline",
                "field-focus-border",
                "field-focus-shadow",
                "field-invalid-focus-shadow",
            ]);
        }
        if self.cards == CardLook::Raised {
            out.push("card-shadow");
        }
        if self.toast == ToastLook::Floating {
            out.push("toast-shadow");
        }
        if self.toast_action == ToastActionLook::Link {
            out.extend([
                "toast-action-h",
                "toast-action-px",
                "toast-action-bw",
                "toast-action-fg",
                "toast-action-hover-bg",
                "toast-action-hover-dec",
                "toast-action-size",
                "toast-action-weight",
                "toast-action-line",
            ]);
        }
        if self.empty == EmptyLook::Plain {
            out.push("empty-border");
        }
        match self.group_label {
            GroupLabelLook::Plain => {}
            GroupLabelLook::Rule => out.extend(["nav-rule-content", "nav-rule-gap"]),
            GroupLabelLook::Dotted => {
                out.extend([
                    "nav-rule-content",
                    "nav-rule-gap",
                    "nav-rule-h",
                    "nav-rule-bg",
                ]);
            }
        }
        if self.sidebar_count == SidebarCountLook::Chip {
            out.extend([
                "nav-count-display",
                "nav-count-h",
                "nav-count-px",
                "nav-count-radius",
                "nav-count-bg",
            ]);
        }
        if self.nav_current == NavCurrentLook::Flat {
            out.push("nav-current-shadow");
        }
        if self.fact_label == FactLabelLook::AsWritten {
            out.push("fact-label-case");
        }
        out.into_iter().map(str::to_owned).collect()
    }

    /// The choice look `at` of [`LOOK_TABLE`] makes: its place among the look's choices, 0 for
    /// the toolkit's own.
    fn choice(&self, at: usize) -> usize {
        match at {
            0 => self.button_focus as usize,
            1 => self.field_focus as usize,
            2 => self.cards as usize,
            3 => self.toast as usize,
            4 => self.toast_action as usize,
            5 => self.empty as usize,
            6 => self.group_label as usize,
            7 => self.sidebar_count as usize,
            8 => self.nav_current as usize,
            9 => self.fact_label as usize,
            _ => 0,
        }
    }

    /// Makes look `at` of [`LOOK_TABLE`] its choice `choice`. `None` for a look or a choice
    /// the table doesn't have.
    fn set_choice(&mut self, at: usize, choice: usize) -> Option<()> {
        match (at, choice) {
            (0, 0) => self.button_focus = ButtonFocusLook::Outline,
            (0, 1) => self.button_focus = ButtonFocusLook::Ring,
            (0, 2) => self.button_focus = ButtonFocusLook::Halo,
            (1, 0) => self.field_focus = FieldFocusLook::Outline,
            (1, 1) => self.field_focus = FieldFocusLook::Ring,
            (1, 2) => self.field_focus = FieldFocusLook::Halo,
            (2, 0) => self.cards = CardLook::Flat,
            (2, 1) => self.cards = CardLook::Raised,
            (3, 0) => self.toast = ToastLook::Flat,
            (3, 1) => self.toast = ToastLook::Floating,
            (4, 0) => self.toast_action = ToastActionLook::Button,
            (4, 1) => self.toast_action = ToastActionLook::Link,
            (5, 0) => self.empty = EmptyLook::Dashed,
            (5, 1) => self.empty = EmptyLook::Plain,
            (6, 0) => self.group_label = GroupLabelLook::Plain,
            (6, 1) => self.group_label = GroupLabelLook::Rule,
            (6, 2) => self.group_label = GroupLabelLook::Dotted,
            (7, 0) => self.sidebar_count = SidebarCountLook::Text,
            (7, 1) => self.sidebar_count = SidebarCountLook::Chip,
            (8, 0) => self.nav_current = NavCurrentLook::Raised,
            (8, 1) => self.nav_current = NavCurrentLook::Flat,
            (9, 0) => self.fact_label = FactLabelLook::Upper,
            (9, 1) => self.fact_label = FactLabelLook::AsWritten,
            _ => return None,
        }
        Some(())
    }

    /// Its part of the short form: `-l`, then each look's letter and its choice's for each look
    /// not at the toolkit's own. Nothing when every look is.
    fn form(&self, out: &mut String) {
        if self.is_empty() {
            return;
        }
        out.push_str("-l");
        for (at, (_, key, _)) in LOOK_TABLE.iter().enumerate() {
            let choice = self.choice(at);
            if choice != 0 {
                out.push(*key);
                out.push(char::from(b'a' + u8::try_from(choice).unwrap_or(0)));
            }
        }
    }

    /// Reads the short form's looks (the text after `-l`). `None` for anything but pairs in
    /// order, each a look's letter and a choice other than the toolkit's own.
    fn read_form(&mut self, text: &str) -> Option<()> {
        if text.is_empty() || !text.len().is_multiple_of(2) || !self.is_empty() {
            return None;
        }
        let mut last = None;
        for &[key, code] in text.as_bytes().as_chunks::<2>().0 {
            let key = char::from(key);
            if last.is_some_and(|last| key <= last) {
                return None;
            }
            last = Some(key);
            let at = LOOK_TABLE.iter().position(|(_, k, _)| *k == key)?;
            // The toolkit's own choice is never written, so its letter is refused.
            let choice = usize::from(code.checked_sub(b'a')?);
            if choice == 0 {
                return None;
            }
            self.set_choice(at, choice)?;
        }
        Some(())
    }

    /// Its stored form: each look not at the toolkit's own, by its name, as its choice's name.
    fn json(&self, map: &mut Map<String, Value>) {
        for (at, (name, _, choices)) in LOOK_TABLE.iter().enumerate() {
            let choice = self.choice(at);
            if choice != 0 {
                map.insert(
                    (*name).to_owned(),
                    Value::String(choices[choice].to_owned()),
                );
            }
        }
    }

    /// Reads the stored look `name`, if it is one: `false` when it isn't a look.
    fn parse_json_field(
        &mut self,
        name: &str,
        value: &Value,
        errors: &mut Vec<(String, String)>,
    ) -> bool {
        let Some(at) = LOOK_TABLE.iter().position(|(look, _, _)| *look == name) else {
            return false;
        };
        let choices = LOOK_TABLE[at].2;
        let chosen = value
            .as_str()
            .and_then(|text| choices.iter().position(|choice| *choice == text));
        if chosen
            .and_then(|choice| self.set_choice(at, choice))
            .is_none()
        {
            errors.push((
                format!("shape.{name}"),
                ThemeFieldKind::Look { choices }.rule(),
            ));
        }
        true
    }

    fn rust(&self, out: &mut String) {
        if self.is_empty() {
            return;
        }
        out.push_str("\n        .looks(\n            Looks::new()");
        match self.button_focus {
            ButtonFocusLook::Outline => {}
            ButtonFocusLook::Ring => {
                out.push_str("\n                .button_focus(ButtonFocusLook::Ring)");
            }
            ButtonFocusLook::Halo => {
                out.push_str("\n                .button_focus(ButtonFocusLook::Halo)");
            }
        }
        match self.field_focus {
            FieldFocusLook::Outline => {}
            FieldFocusLook::Ring => {
                out.push_str("\n                .field_focus(FieldFocusLook::Ring)");
            }
            FieldFocusLook::Halo => {
                out.push_str("\n                .field_focus(FieldFocusLook::Halo)");
            }
        }
        if self.cards == CardLook::Raised {
            out.push_str("\n                .cards(CardLook::Raised)");
        }
        if self.toast == ToastLook::Floating {
            out.push_str("\n                .toast(ToastLook::Floating)");
        }
        if self.toast_action == ToastActionLook::Link {
            out.push_str("\n                .toast_action(ToastActionLook::Link)");
        }
        if self.empty == EmptyLook::Plain {
            out.push_str("\n                .empty(EmptyLook::Plain)");
        }
        match self.group_label {
            GroupLabelLook::Plain => {}
            GroupLabelLook::Rule => {
                out.push_str("\n                .group_label(GroupLabelLook::Rule)");
            }
            GroupLabelLook::Dotted => {
                out.push_str("\n                .group_label(GroupLabelLook::Dotted)");
            }
        }
        if self.sidebar_count == SidebarCountLook::Chip {
            out.push_str("\n                .sidebar_count(SidebarCountLook::Chip)");
        }
        if self.nav_current == NavCurrentLook::Flat {
            out.push_str("\n                .nav_current(NavCurrentLook::Flat)");
        }
        if self.fact_label == FactLabelLook::AsWritten {
            out.push_str("\n                .fact_label(FactLabelLook::AsWritten)");
        }
        out.push_str(",\n        )");
    }

    fn rust_names(&self, names: &mut Vec<&'static str>) {
        if self.is_empty() {
            return;
        }
        names.push("Looks");
        if self.button_focus != ButtonFocusLook::Outline {
            names.push("ButtonFocusLook");
        }
        if self.field_focus != FieldFocusLook::Outline {
            names.push("FieldFocusLook");
        }
        if self.cards != CardLook::Flat {
            names.push("CardLook");
        }
        if self.toast != ToastLook::Flat {
            names.push("ToastLook");
        }
        if self.toast_action != ToastActionLook::Button {
            names.push("ToastActionLook");
        }
        if self.empty != EmptyLook::Dashed {
            names.push("EmptyLook");
        }
        if self.group_label != GroupLabelLook::Plain {
            names.push("GroupLabelLook");
        }
        if self.sidebar_count != SidebarCountLook::Text {
            names.push("SidebarCountLook");
        }
        if self.nav_current != NavCurrentLook::Raised {
            names.push("NavCurrentLook");
        }
        if self.fact_label != FactLabelLook::Upper {
            names.push("FactLabelLook");
        }
    }
}

/// What kind of value a slot holds, and so how it is checked, written and read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A corner: 0 to 32 px, or a pill.
    Corner,
    /// A text size: 10 to 72 px.
    Size,
    /// A line height in hundredths: 100 to 200.
    Line,
    /// A weight: 400, 500, 600 or 700.
    Weight,
    /// Tracking in thousandths of an em: -60 to 100.
    Tracking,
    /// A [`Face`].
    Face,
    /// A length from the first to the second px.
    Length(u16, u16),
    /// A stroke's width in hundredths of a px: 100 to 300.
    Stroke,
    /// An [`Elevation`] other than flat.
    Elevation,
}

/// What the short form adds to a tracking value, so it is never negative.
const TRACKING_OFFSET: i32 = 60;

/// What a line-height slot adds to a px value (`10..=120`) so it stays distinct from
/// ratio hundredths (`100..=200`) while fitting in the same two base-36 digits (`<= 1295`).
const LINE_PX_OFFSET: i32 = 1000;
const LEAST_LINE_PX: i32 = 10;
const MOST_LINE_PX: i32 = 120;

impl Kind {
    /// How many characters a value takes in the short form.
    const fn width(self) -> usize {
        match self {
            Self::Corner | Self::Weight | Self::Face | Self::Elevation => 1,
            Self::Size | Self::Line | Self::Tracking | Self::Stroke => 2,
            Self::Length(..) => 3,
        }
    }

    /// Whether `value` is in range.
    fn holds(self, value: i32) -> bool {
        match self {
            Self::Corner => (0..=MOST_CORNER).contains(&value) || value == PILL,
            Self::Size => (10..=72).contains(&value),
            Self::Line => {
                (100..=200).contains(&value)
                    || (LINE_PX_OFFSET + LEAST_LINE_PX..=LINE_PX_OFFSET + MOST_LINE_PX)
                        .contains(&value)
            }
            Self::Weight => matches!(value, 400 | 500 | 600 | 700),
            Self::Tracking => (-60..=100).contains(&value),
            Self::Stroke => (100..=300).contains(&value),
            Self::Face => Face::of(value).is_some(),
            Self::Length(least, most) => (i32::from(least)..=i32::from(most)).contains(&value),
            Self::Elevation => value == 1,
        }
    }

    /// What a stored theme's field of this kind holds, as [`fields`](super::fields) lists it.
    const fn field(self) -> ThemeFieldKind {
        match self {
            Self::Corner => ThemeFieldKind::Corner,
            Self::Size => ThemeFieldKind::Size,
            Self::Line => ThemeFieldKind::Line,
            Self::Weight => ThemeFieldKind::Weight,
            Self::Tracking => ThemeFieldKind::Tracking,
            Self::Face => ThemeFieldKind::Face,
            Self::Length(least, most) => ThemeFieldKind::Length { least, most },
            Self::Stroke => ThemeFieldKind::Stroke,
            Self::Elevation => ThemeFieldKind::Elevation,
        }
    }

    /// Why a value out of range is refused.
    fn rule(self) -> String {
        self.field().rule()
    }

    /// The value as CSS.
    fn css(self, value: i32, out: &mut String) {
        match self {
            Self::Corner | Self::Size | Self::Length(..) => {
                let _ = write!(out, "{value}px");
            }
            Self::Line if value >= LINE_PX_OFFSET => {
                let _ = write!(out, "{}px", value - LINE_PX_OFFSET);
            }
            Self::Line | Self::Stroke => out.push_str(&decimal(value, 2)),
            Self::Weight => {
                let _ = write!(out, "{value}");
            }
            Self::Tracking => {
                let _ = write!(out, "{}em", decimal(value, 3));
            }
            Self::Face => out.push_str(Face::of(value).map_or("inherit", Face::css)),
            Self::Elevation => {}
        }
    }

    /// The value in the short form: only `[0-9a-z]`.
    fn encode(self, value: i32, out: &mut String) {
        let digit = |n: i32| char::from_digit(n.unsigned_abs() % 36, 36).unwrap_or(UNSET);
        match self {
            Self::Corner if value == PILL => out.push('x'),
            Self::Corner | Self::Elevation => out.push(digit(value)),
            Self::Weight => out.push(digit(value / 100)),
            Self::Face => out.push(Face::of(value).map_or(UNSET, Face::letter)),
            Self::Size | Self::Line | Self::Tracking | Self::Stroke => {
                let value = if self == Self::Tracking {
                    value + TRACKING_OFFSET
                } else {
                    value
                };
                out.push(digit(value / 36));
                out.push(digit(value));
            }
            Self::Length(..) => {
                out.push(digit(value / 1296));
                out.push(digit(value / 36));
                out.push(digit(value));
            }
        }
    }

    /// The value a short form's characters hold, if they are one, in range.
    fn decode(self, text: &str) -> Option<i32> {
        if !text
            .bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
        {
            return None;
        }
        let number = || i32::try_from(u32::from_str_radix(text, 36).ok()?).ok();
        let value = match self {
            Self::Corner if text == "x" => PILL,
            Self::Corner
            | Self::Size
            | Self::Line
            | Self::Stroke
            | Self::Length(..)
            | Self::Elevation => number()?,
            Self::Weight => number()? * 100,
            Self::Tracking => number()? - TRACKING_OFFSET,
            Self::Face => Face::ALL
                .into_iter()
                .find(|face| text.len() == 1 && text.starts_with(face.letter()))?
                .value(),
        };
        self.holds(value).then_some(value)
    }

    /// The value in a stored theme.
    fn json(self, value: i32) -> String {
        match self {
            Self::Corner if value == PILL => "pill".to_owned(),
            Self::Corner | Self::Size | Self::Length(..) => format!("{value}px"),
            Self::Line if value >= LINE_PX_OFFSET => format!("{}px", value - LINE_PX_OFFSET),
            Self::Line | Self::Stroke => decimal(value, 2),
            Self::Weight => value.to_string(),
            Self::Tracking => format!("{}em", decimal(value, 3)),
            Self::Face => Face::of(value).map_or("", Face::id).to_owned(),
            Self::Elevation => "soft".to_owned(),
        }
    }

    /// The value a stored theme's text holds, if it is one, in range.
    fn parse_json(self, text: &str) -> Option<i32> {
        let value = match self {
            Self::Corner if text == "pill" => PILL,
            Self::Corner | Self::Size | Self::Length(..) => {
                let digits = text.strip_suffix("px")?;
                if digits.is_empty()
                    || digits.len() > 4
                    || !digits.bytes().all(|b| b.is_ascii_digit())
                {
                    return None;
                }
                digits.parse().ok()?
            }
            Self::Line => {
                if let Some(digits) = text.strip_suffix("px") {
                    if digits.is_empty()
                        || digits.len() > 3
                        || !digits.bytes().all(|b| b.is_ascii_digit())
                    {
                        return None;
                    }
                    LINE_PX_OFFSET + digits.parse::<i32>().ok()?
                } else {
                    parse_decimal(text, 2)?
                }
            }
            Self::Stroke => parse_decimal(text, 2)?,
            Self::Weight => {
                if !text.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                text.parse().ok()?
            }
            Self::Tracking => parse_decimal(text.strip_suffix("em")?, 3)?,
            Self::Face => Face::ALL
                .into_iter()
                .find(|face| face.id() == text)?
                .value(),
            Self::Elevation if text == "soft" => 1,
            Self::Elevation => return None,
        };
        self.holds(value).then_some(value)
    }

    /// The value as Rust, for [`Theme::to_rust`](super::Theme::to_rust).
    fn rust(self, value: i32) -> String {
        match self {
            Self::Corner => match Corner::of(value) {
                Corner::Pill => "Corner::Pill".to_owned(),
                Corner::Px(n) => format!("Corner::Px({n})"),
            },
            Self::Size | Self::Weight | Self::Length(..) => value.to_string(),
            Self::Line | Self::Tracking | Self::Stroke => {
                let text = decimal(value, if self == Self::Tracking { 3 } else { 2 });
                if text.contains('.') {
                    text
                } else {
                    format!("{text}.0")
                }
            }
            Self::Face => match Face::of(value) {
                Some(Face::Display) => "Face::Display".to_owned(),
                Some(Face::Mono) => "Face::Mono".to_owned(),
                _ => "Face::Text".to_owned(),
            },
            Self::Elevation => "Elevation::Soft".to_owned(),
        }
    }
}

/// `value` with `places` decimal places, without trailing zeros: `115, 2` is `1.15`, `-25, 3`
/// is `-0.025`, `100, 2` is `1`.
fn decimal(value: i32, places: u32) -> String {
    let scale = 10_i32.pow(places);
    let (whole, part) = (value.abs() / scale, value.abs() % scale);
    let sign = if value < 0 { "-" } else { "" };
    if part == 0 {
        return format!("{sign}{whole}");
    }
    let digits = format!("{part:0width$}", width = places as usize);
    format!("{sign}{whole}.{}", digits.trim_end_matches('0'))
}

/// A decimal with at most `places` places, as a whole number of its smallest unit:
/// `1.15, 2` is `115`. `None` for anything else.
fn parse_decimal(text: &str, places: u32) -> Option<i32> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text),
    };
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let ok = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty()
        || whole.len() > 3
        || !ok(whole)
        || !ok(part)
        || part.len() > places as usize
    {
        return None;
    }
    if digits.ends_with('.') {
        return None;
    }
    let scale = 10_i32.pow(places);
    let part: i32 = format!("{part:0<width$}", width = places as usize)
        .parse()
        .ok()?;
    Some(sign * (whole.parse::<i32>().ok()? * scale + part))
}

/// One value a shape can set.
struct Slot {
    /// The custom property's stem and suffix, without `--`: `radius-button` and nothing, or
    /// `text-h1` and `size`. Its whole name is also its name in a stored theme and in errors.
    stem: &'static str,
    suffix: &'static str,
    kind: Kind,
    /// Its group's tag in the short form, and its entry's letter in the group. The slots of
    /// one entry follow each other.
    group: char,
    key: char,
    /// The builder method that sets it, for the Rust export: its group's builder's for a
    /// corner or a size, its text style's for a value of one.
    method: &'static str,
    /// Whether the token layer writes it for every theme (`--sidebar-w`, `--topbar-h`), so a
    /// part of the page drawn in another theme gets that theme's from the layer.
    layered: bool,
}

impl Slot {
    /// The custom property, without `--`.
    fn name(&self) -> String {
        if self.suffix.is_empty() {
            self.stem.to_owned()
        } else {
            format!("{}-{}", self.stem, self.suffix)
        }
    }
}

/// Each kind of part's corner: its custom property, its letter and its method.
const CORNER_TABLE: [(&str, char, &str); PARTS] = [
    ("radius-button", 'a', "button"),
    ("radius-badge", 'b', "badge"),
    ("radius-toggle", 'c', "toggle"),
    ("radius-avatar", 'd', "avatar"),
    ("radius-field", 'e', "field"),
    ("radius-nav", 'f', "nav"),
    ("radius-card", 'g', "card"),
    ("radius-panel", 'h', "panel"),
    ("radius-overlay", 'i', "overlay"),
    // `j` stays unused: a test holds it as a key no part has.
    ("radius-sidebar-card", 'k', "sidebar_card"),
    ("radius-toast", 'l', "toast"),
    ("radius-chip", 'm', "chip"),
    ("radius-count", 'n', "count"),
    ("radius-empty-media", 'o', "empty_media"),
    ("radius-tab-count", 'p', "tab_count"),
    ("radius-tag", 'q', "tag"),
    // The activity stream's parts.
    ("radius-activity", 'u', "activity"),
    ("radius-activity-inset", 'v', "activity_inset"),
    ("radius-composer", 'w', "composer"),
    // A record page's header.
    ("radius-record", 'x', "record"),
];

/// Where the type scale's slots start.
const TYPE_AT: usize = PARTS;

/// Where the sizes' slots start.
const SIZES_AT: usize = TYPE_AT + STEPS * FIELDS;

/// Where the elevation's slot is.
const ELEVATION_AT: usize = SIZES_AT + SIZES;

/// Where the sizes of the second group start: they have a group of their own, since every key of
/// the sizes' group is taken.
const MORE_AT: usize = ELEVATION_AT + 1;

/// Where the sizes of the third group (`-b`) start.
const EXTRA_AT: usize = MORE_AT + MORE;

/// Where the sizes of a record page's parts and the tabs (`-d`) start.
const RECORD_AT: usize = EXTRA_AT + EXTRA;

/// Where the sizes of the activity stream's group (`-g`) start.
const STREAM_AT: usize = RECORD_AT + RECORD;

/// How many slots there are.
const SLOT_COUNT: usize = STREAM_AT + STREAM;

/// Every value a shape can set in flat slots, in the order a sheet writes them: the corners,
/// one slot a part, then the type scale, five slots a kind of text, then the sizes and the
/// elevation.
fn slots() -> &'static [Slot] {
    static SLOTS: LazyLock<Vec<Slot>> = LazyLock::new(|| {
        let mut slots = Vec::with_capacity(SLOT_COUNT);
        for (stem, key, method) in CORNER_TABLE {
            slots.push(Slot {
                stem,
                suffix: "",
                kind: Kind::Corner,
                group: 'c',
                key,
                method,
                layered: false,
            });
        }
        for (at, (stem, key, _)) in STEP_TABLE.into_iter().enumerate() {
            for (suffix, kind, method) in FIELD_TABLE {
                slots.push(Slot {
                    stem,
                    suffix,
                    kind,
                    group: if at < FIRST_STEPS {
                        't'
                    } else if at < SECOND_STEPS {
                        'u'
                    } else if at < ACTIVITY_STEPS_AT {
                        'v'
                    } else {
                        'x'
                    },
                    key,
                    method,
                    layered: false,
                });
            }
        }
        for (at, (stem, least, most, _, method, layered)) in SIZE_TABLE.into_iter().enumerate() {
            slots.push(Slot {
                stem,
                suffix: "",
                kind: Kind::Length(least, most),
                group: 's',
                key: char::from(b'a' + u8::try_from(at).unwrap_or(0)),
                method,
                layered,
            });
        }
        slots.push(Slot {
            stem: "elevation",
            suffix: "",
            kind: Kind::Elevation,
            group: 'e',
            key: 'a',
            method: "elevation",
            layered: false,
        });
        for (at, (stem, least, most, _, method, layered)) in MORE_TABLE.into_iter().enumerate() {
            slots.push(Slot {
                stem,
                suffix: "",
                kind: if stem == "icon-stroke" {
                    Kind::Stroke
                } else {
                    Kind::Length(least, most)
                },
                group: 'a',
                key: char::from(b'a' + u8::try_from(at).unwrap_or(0)),
                method,
                layered,
            });
        }
        for (at, (stem, least, most, _, method, layered)) in EXTRA_TABLE.into_iter().enumerate() {
            slots.push(Slot {
                stem,
                suffix: "",
                kind: Kind::Length(least, most),
                group: 'b',
                key: char::from(b'a' + u8::try_from(at).unwrap_or(0)),
                method,
                layered,
            });
        }
        for (at, (stem, least, most, _, method, layered)) in RECORD_TABLE.into_iter().enumerate() {
            slots.push(Slot {
                stem,
                suffix: "",
                kind: Kind::Length(least, most),
                group: 'd',
                key: char::from(b'a' + u8::try_from(at).unwrap_or(0)),
                method,
                layered,
            });
        }
        for (at, (stem, least, most, _, method, layered)) in STREAM_TABLE.into_iter().enumerate() {
            slots.push(Slot {
                stem,
                suffix: "",
                kind: Kind::Length(least, most),
                group: 'g',
                key: char::from(b'a' + u8::try_from(at).unwrap_or(0)),
                method,
                layered,
            });
        }
        slots
    });
    &SLOTS
}

/// The short form's flat-slot groups, in the order they are written.
const SLOT_GROUPS: [char; 11] = ['c', 't', 'u', 'v', 'x', 's', 'e', 'a', 'b', 'd', 'g'];

/// Every short form group [`Shape`] owns, in the order they are written.
const GROUPS: [char; 13] = [
    'c', 't', 'u', 'v', 'x', 's', 'e', 'a', 'b', 'd', 'g', 'w', 'l',
];

/// The stem of the focus ring's offset, which also sets the border a field keeps under it.
const FOCUS_OFFSET: &str = "focus-offset";

/// The marker of a value left unset inside a short form's entry: a letter no value uses.
const UNSET: char = 'z';

/// Everything a theme says beyond its [`ThemeSpec`](super::ThemeSpec) but colours: the
/// corners of each kind of part and the type scale. A theme takes it with
/// [`Theme::with_shape`](super::Theme::with_shape), which checks every value; a built-in
/// theme has the default shape, which sets nothing.
///
/// ```
/// use navree_ui::theme::{Corner, Corners, Face, Shape, TextStyle, Theme, ThemeId, TypeScale};
///
/// let shape = Shape::new()
///     .corners(
///         Corners::new()
///             .button(Corner::Pill)
///             .badge(Corner::Pill)
///             .field(Corner::Px(12))
///             .card(Corner::Px(16)),
///     )
///     .type_scale(TypeScale::new().page_title(TextStyle::px(32).face(Face::Display)));
/// let theme = Theme::NAVREE
///     .renamed(ThemeId::parse("agra").unwrap(), "Agra")
///     .with_shape(shape)
///     .unwrap();
/// let css = theme.css().unwrap();
/// assert!(css.contains("--radius-button:999px"));
/// assert!(css.contains("--text-page-title-size:32px"));
/// assert!(theme.short_form().starts_with("v1-"));
///
/// let refused = Shape::new().corners(Corners::new().card(Corner::Px(33)));
/// assert!(Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra").with_shape(refused).is_err());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Shape {
    corners: Corners,
    type_scale: TypeScale,
    sizes: Sizes,
    elevation: Elevation,
    shadows: Shadows,
    looks: Looks,
}

impl Shape {
    /// The longest short-form segments a [`Shape`] can write.
    pub(crate) const FORM_MOST: usize = Corners::FORM_MOST
        + TypeScale::FORM_MOST
        + Sizes::FORM_MOST
        + Elevation::FORM_MOST
        + Shadows::FORM_MOST
        + Looks::FORM_MOST;

    /// Sets nothing: every part as the spec draws it.
    pub const fn new() -> Self {
        Self {
            corners: Corners::new(),
            type_scale: TypeScale::new(),
            sizes: Sizes::new(),
            elevation: Elevation::Flat,
            shadows: Shadows::new(),
            looks: Looks::new(),
        }
    }

    /// The corners of each kind of part, in place of any set before.
    pub const fn corners(mut self, corners: Corners) -> Self {
        self.corners = corners;
        self
    }

    /// The type scale, in place of any set before.
    pub const fn type_scale(mut self, type_scale: TypeScale) -> Self {
        self.type_scale = type_scale;
        self
    }

    /// The sizes of controls, fields, the shell, the page, cards, empty blocks and chips, in
    /// place of any set before.
    pub const fn sizes(mut self, sizes: Sizes) -> Self {
        self.sizes = sizes;
        self
    }

    /// How raised and floating parts stand off the page.
    pub const fn elevation(mut self, elevation: Elevation) -> Self {
        self.elevation = elevation;
        self
    }

    /// Custom shadows for raised controls, floating overlays and raised cards, in place of
    /// any set before. Overrides what [`Elevation::Soft`] writes for the same shadow slot.
    pub const fn shadows(mut self, shadows: Shadows) -> Self {
        self.shadows = shadows;
        self
    }

    /// Discrete style choices across the toolkit's parts, in place of any set before.
    pub const fn looks(mut self, looks: Looks) -> Self {
        self.looks = looks;
        self
    }

    /// Whether it sets nothing.
    pub fn is_default(&self) -> bool {
        *self == Self::new()
    }

    /// The value of slot `at`, if set.
    fn get(&self, at: usize) -> Option<i32> {
        match at {
            0..TYPE_AT => self.corners.0[at].map(Corner::value),
            TYPE_AT..SIZES_AT => {
                let at = at - TYPE_AT;
                self.type_scale.0[at / FIELDS].0[at % FIELDS]
            }
            SIZES_AT..ELEVATION_AT => self.sizes.0[at - SIZES_AT],
            ELEVATION_AT => self.elevation.value(),
            MORE_AT..EXTRA_AT => self.sizes.1[at - MORE_AT],
            EXTRA_AT..RECORD_AT => self.sizes.2[at - EXTRA_AT],
            RECORD_AT..STREAM_AT => self.sizes.3[at - RECORD_AT],
            STREAM_AT..SLOT_COUNT => self.sizes.4[at - STREAM_AT],
            _ => None,
        }
    }

    /// Sets slot `at` to a value already checked.
    fn set(&mut self, at: usize, value: i32) {
        match at {
            0..TYPE_AT => self.corners.0[at] = Some(Corner::of(value)),
            TYPE_AT..SIZES_AT => {
                let at = at - TYPE_AT;
                self.type_scale.0[at / FIELDS].0[at % FIELDS] = Some(value);
            }
            SIZES_AT..ELEVATION_AT => self.sizes.0[at - SIZES_AT] = Some(value),
            ELEVATION_AT if value == 1 => self.elevation = Elevation::Soft,
            MORE_AT..EXTRA_AT => self.sizes.1[at - MORE_AT] = Some(value),
            EXTRA_AT..RECORD_AT => self.sizes.2[at - EXTRA_AT] = Some(value),
            RECORD_AT..STREAM_AT => self.sizes.3[at - RECORD_AT] = Some(value),
            STREAM_AT..SLOT_COUNT => self.sizes.4[at - STREAM_AT] = Some(value),
            _ => {}
        }
    }

    /// Every slot it sets, with its value, in [`slots`]' order.
    fn values(&self) -> impl Iterator<Item = (&'static Slot, i32)> + '_ {
        slots()
            .iter()
            .enumerate()
            .filter_map(|(at, slot)| self.get(at).map(|value| (slot, value)))
    }

    /// The values out of range, each by its name with why: empty when every value holds.
    pub(crate) fn errors(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = self
            .values()
            .filter(|(slot, value)| !slot.kind.holds(*value))
            .map(|(slot, _)| (slot.name(), slot.kind.rule()))
            .collect();
        self.shadows.errors(&mut out);
        out
    }

    /// `;--name:value` for every value it sets; for an elevation, its two shadows, derived from
    /// `spec`'s palettes unless overridden by [`Shadows`].
    pub(crate) fn css(&self, spec: &super::ThemeSpec, out: &mut String) {
        for (slot, value) in self.values() {
            if slot.kind == Kind::Elevation {
                if self.shadows.raised.is_empty() {
                    elevation_raised(spec, out);
                }
                if self.shadows.floating.is_empty() {
                    elevation_floating(spec, out);
                }
                continue;
            }
            let _ = write!(out, ";--{}:", slot.name());
            slot.kind.css(value, out);
            if slot.stem == FOCUS_OFFSET {
                // A ring set apart from a field leaves its border as it is.
                out.push_str(";--focus-border:var(--line-2)");
            }
        }
        for (name, slot, value) in self.followed() {
            let _ = write!(out, ";--{name}:");
            slot.kind.css(value, out);
        }
        self.shadows.css(out);
        self.looks.css(out);
    }

    /// What a shared step gives the kinds of text that follow it ([`FOLLOWS`]): the custom
    /// property, the slot it takes the value from and the value, for each value the follower
    /// has not set itself.
    fn followed(&self) -> impl Iterator<Item = (String, &'static Slot, i32)> + '_ {
        FOLLOWS.iter().flat_map(move |(follower, source, fields)| {
            self.values().filter_map(move |(slot, value)| {
                if slot.stem != *source || !fields.contains(&slot.suffix) {
                    return None;
                }
                let name = format!("{follower}-{}", slot.suffix);
                let own = slots()
                    .iter()
                    .position(|other| other.name() == name)
                    .and_then(|at| self.get(at));
                own.is_none().then_some((name, slot, value))
            })
        })
    }

    /// The custom properties it sets, which a part of the page drawn in another theme must
    /// not inherit.
    pub(crate) fn names(&self) -> impl Iterator<Item = String> + '_ {
        let own = self
            .values()
            .filter(|(slot, _)| !slot.layered)
            .flat_map(|(slot, _)| match slot.kind {
                Kind::Elevation => {
                    let mut names = Vec::with_capacity(2);
                    if self.shadows.raised.is_empty() {
                        names.push("shadow-raised".to_owned());
                    }
                    if self.shadows.floating.is_empty() {
                        names.push("shadow-floating".to_owned());
                    }
                    names
                }
                _ if slot.stem == FOCUS_OFFSET => vec![slot.name(), "focus-border".to_owned()],
                _ => vec![slot.name()],
            });
        own.chain(self.followed().map(|(name, ..)| name))
            .chain(self.shadows.names())
            .chain(self.looks.names())
    }

    /// Its part of the short form: a `-` and a group's tag, then an entry for each key with a
    /// value set (the key, then each of its slots' value or `z`s), for each group that has
    /// one. Nothing for the default shape.
    pub(crate) fn form(&self, out: &mut String) {
        let slots = slots();
        for group in SLOT_GROUPS {
            let mut written = false;
            let mut at = 0;
            while at < slots.len() {
                let (own, key) = (slots[at].group, slots[at].key);
                // The entry: this slot and the ones after it with its group and key.
                let end = slots[at..]
                    .iter()
                    .position(|slot| slot.group != own || slot.key != key)
                    .map_or(slots.len(), |len| at + len);
                if own == group && (at..end).any(|i| self.get(i).is_some()) {
                    if !written {
                        out.push('-');
                        out.push(group);
                        written = true;
                    }
                    out.push(key);
                    for (i, slot) in slots.iter().enumerate().take(end).skip(at) {
                        match self.get(i) {
                            Some(value) => slot.kind.encode(value, out),
                            None => (0..slot.kind.width()).for_each(|_| out.push(UNSET)),
                        }
                    }
                }
                at = end;
            }
        }
        self.shadows.form(out);
        self.looks.form(out);
    }

    /// Reads the short form's part for `group` (the text after its tag), into this shape.
    /// `None` for anything but entries in order, each in range.
    pub(crate) fn read_group(&mut self, group: char, text: &str) -> Option<()> {
        if group == 'w' {
            return self.shadows.read_form(text);
        }
        if group == 'l' {
            return self.looks.read_form(text);
        }
        let slots = slots();
        let mut rest = text;
        let mut last = None;
        if rest.is_empty() {
            return None;
        }
        while let Some(key) = rest.chars().next() {
            if last.is_some_and(|last| key <= last) {
                return None;
            }
            last = Some(key);
            rest = &rest[key.len_utf8()..];
            let first = slots
                .iter()
                .position(|slot| slot.group == group && slot.key == key)?;
            let mut any = false;
            for (at, slot) in slots.iter().enumerate().skip(first) {
                if slot.group != group || slot.key != key {
                    break;
                }
                let width = slot.kind.width();
                let code = rest.get(..width)?;
                rest = &rest[width..];
                if code.chars().all(|c| c == UNSET) {
                    continue;
                }
                self.set(at, slot.kind.decode(code)?);
                any = true;
            }
            if !any {
                return None;
            }
        }
        Some(())
    }

    /// Whether `group` is one of the short form's.
    pub(crate) fn has_group(group: char) -> bool {
        GROUPS.contains(&group)
    }

    /// Every field of a stored shape, under `at`, in the order [`json`](Self::json) writes them:
    /// each value by [`slots`], then the shadows by [`SHADOW_TABLE`] and the looks by
    /// [`LOOK_TABLE`].
    pub(crate) fn field_entries(at: &str, out: &mut Vec<Entry>) {
        for slot in slots() {
            out.push((
                ThemeFieldGroup::Shape,
                format!("{at}.{}", slot.name()),
                slot.kind.field(),
            ));
        }
        for (name, _, _) in SHADOW_TABLE {
            out.push((
                ThemeFieldGroup::Shadow,
                format!("{at}.{name}"),
                ThemeFieldKind::Shadow,
            ));
        }
        out.push((
            ThemeFieldGroup::Shadow,
            format!("{at}.scrim"),
            ThemeFieldKind::Scrim,
        ));
        for (name, _, choices) in LOOK_TABLE {
            out.push((
                ThemeFieldGroup::Look,
                format!("{at}.{name}"),
                ThemeFieldKind::Look { choices },
            ));
        }
    }

    /// Its stored form: each value by its name.
    pub(crate) fn json(&self) -> Value {
        let mut map = Map::new();
        for (slot, value) in self.values() {
            map.insert(slot.name(), Value::String(slot.kind.json(value)));
        }
        self.shadows.json(&mut map);
        self.looks.json(&mut map);
        Value::Object(map)
    }

    /// Reads a stored shape, naming each field that is wrong under `shape.`.
    pub(crate) fn from_json(value: &Value, errors: &mut Vec<(String, String)>) -> Self {
        let mut shape = Self::new();
        let Value::Object(map) = value else {
            errors.push((
                "shape".to_owned(),
                "Give the shape's values by name, such as \"radius-card\": \"16px\".".to_owned(),
            ));
            return shape;
        };
        for (name, value) in map {
            if shape.shadows.parse_json_field(name, value, errors)
                || shape.looks.parse_json_field(name, value, errors)
            {
                continue;
            }
            let at = format!("shape.{}", super::codec::clip(name));
            let Some(index) = slots().iter().position(|slot| slot.name() == *name) else {
                errors.push((at, "This is not part of a shape.".to_owned()));
                continue;
            };
            let kind = slots()[index].kind;
            match value.as_str().and_then(|text| kind.parse_json(text)) {
                Some(value) => shape.set(index, value),
                None => errors.push((at, kind.rule())),
            }
        }
        shape
    }

    /// The shape as Rust: `Shape::new()` and a call for each group it sets.
    pub(crate) fn rust(&self) -> String {
        let mut out = String::from("Shape::new()");
        if !self.corners.is_empty() {
            out.push_str("\n        .corners(Corners::new()");
            for (slot, value) in self.values().filter(|(slot, _)| slot.group == 'c') {
                let _ = write!(out, ".{}({})", slot.method, slot.kind.rust(value));
            }
            out.push(')');
        }
        if !self.type_scale.is_empty() {
            out.push_str("\n        .type_scale(\n            TypeScale::new()");
            for (step, style) in STEP_TABLE.iter().zip(self.type_scale.0) {
                if style == TextStyle::new() {
                    continue;
                }
                let _ = write!(out, "\n                .{}(", step.2);
                out.push_str(&match style.0[0] {
                    Some(size) => format!("TextStyle::px({size})"),
                    None => "TextStyle::new()".to_owned(),
                });
                for ((_, kind, method), value) in FIELD_TABLE.iter().zip(style.0).skip(1) {
                    if let Some(value) = value {
                        if *kind == Kind::Line && value >= LINE_PX_OFFSET {
                            let _ = write!(out, ".line_px({})", value - LINE_PX_OFFSET);
                        } else {
                            let _ = write!(out, ".{method}({})", kind.rust(value));
                        }
                    }
                }
                out.push(')');
            }
            out.push_str(",\n        )");
        }
        if !self.sizes.is_empty() {
            out.push_str("\n        .sizes(\n            Sizes::new()");
            // Each builder's calls together, in the order its first value comes in the tables; a
            // badge's height and the like on `Sizes` itself.
            let sizes = slots()[SIZES_AT..ELEVATION_AT]
                .iter()
                .zip(SIZE_TABLE)
                .zip(self.sizes.0)
                .chain(
                    slots()[MORE_AT..EXTRA_AT]
                        .iter()
                        .zip(MORE_TABLE)
                        .zip(self.sizes.1),
                )
                .chain(
                    slots()[EXTRA_AT..RECORD_AT]
                        .iter()
                        .zip(EXTRA_TABLE)
                        .zip(self.sizes.2),
                )
                .chain(
                    slots()[RECORD_AT..STREAM_AT]
                        .iter()
                        .zip(RECORD_TABLE)
                        .zip(self.sizes.3),
                )
                .chain(
                    slots()[STREAM_AT..]
                        .iter()
                        .zip(STREAM_TABLE)
                        .zip(self.sizes.4),
                );
            let mut groups: Vec<(&str, String)> = Vec::new();
            for ((slot, row), value) in sizes {
                let Some(value) = value else { continue };
                let call = format!(".{}({})", slot.method, slot.kind.rust(value));
                let builder = row.3;
                match groups
                    .iter_mut()
                    .find(|(name, _)| !builder.is_empty() && *name == builder)
                {
                    Some((_, calls)) => calls.push_str(&call),
                    None => groups.push((builder, call)),
                }
            }
            for (builder, calls) in groups {
                if builder.is_empty() {
                    let _ = write!(out, "\n                {calls}");
                } else {
                    let method = SIZE_BUILDERS
                        .iter()
                        .find(|(name, _)| *name == builder)
                        .map_or("", |(_, method)| *method);
                    let _ = write!(out, "\n                .{method}({builder}::new(){calls})");
                }
            }
            out.push_str(",\n        )");
        }
        if self.elevation != Elevation::Flat {
            out.push_str("\n        .elevation(Elevation::Soft)");
        }
        self.shadows.rust(&mut out);
        self.looks.rust(&mut out);
        out
    }

    /// The names a Rust export of it uses from the theme module.
    pub(crate) fn rust_names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if !self.corners.is_empty() {
            names.extend(["Corner", "Corners"]);
        }
        if self.type_scale.0.iter().any(|style| style.0[4].is_some()) {
            names.push("Face");
        }
        if !self.type_scale.is_empty() {
            names.extend(["TextStyle", "TypeScale"]);
        }
        for (builder, _) in SIZE_BUILDERS {
            if SIZE_TABLE
                .iter()
                .zip(self.sizes.0)
                .chain(MORE_TABLE.iter().zip(self.sizes.1))
                .chain(EXTRA_TABLE.iter().zip(self.sizes.2))
                .chain(RECORD_TABLE.iter().zip(self.sizes.3))
                .chain(STREAM_TABLE.iter().zip(self.sizes.4))
                .any(|(row, value)| row.3 == builder && value.is_some())
            {
                names.push(builder);
            }
        }
        if !self.sizes.is_empty() {
            names.push("Sizes");
        }
        if self.elevation != Elevation::Flat {
            names.push("Elevation");
        }
        if self.shadows.has_shadows() {
            names.push("Shadow");
        }
        if !self.shadows.is_empty() {
            names.push("Shadows");
        }
        self.looks.rust_names(&mut names);
        if !self.is_default() {
            names.push("Shape");
        }
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_lists_every_slot_shadow_and_look() {
        let count = |group| {
            crate::theme::fields()
                .iter()
                .filter(|field| field.group == group)
                .count()
        };
        assert_eq!(count(ThemeFieldGroup::Shape), SLOT_COUNT);
        assert_eq!(count(ThemeFieldGroup::Shadow), SHADOW_TABLE.len() + 1);
        assert_eq!(count(ThemeFieldGroup::Look), LOOK_COUNT);
    }

    #[test]
    fn every_look_reads_and_writes_each_of_its_choices_by_the_table() {
        for (at, (name, key, choices)) in LOOK_TABLE.iter().enumerate() {
            assert!(
                !LOOK_TABLE[..at]
                    .iter()
                    .any(|(other, other_key, _)| other == name || other_key == key),
                "{name}"
            );
            for (choice, chosen) in choices.iter().enumerate() {
                let mut looks = Looks::new();
                assert_eq!(looks.set_choice(at, choice), Some(()), "{name} {chosen}");
                for other in 0..LOOK_COUNT {
                    let expected = if other == at { choice } else { 0 };
                    assert_eq!(looks.choice(other), expected, "{name} {chosen}");
                }
                let mut map = Map::new();
                looks.json(&mut map);
                let written = (choice != 0).then(|| Value::String((*chosen).to_owned()));
                assert_eq!(map.get(*name), written.as_ref(), "{name} {chosen}");
                assert_eq!(map.len(), usize::from(choice != 0), "{name} {chosen}");
            }
            assert_eq!(Looks::new().set_choice(at, choices.len()), None, "{name}");
        }
        assert_eq!(Looks::new().set_choice(LOOK_COUNT, 0), None);
    }

    fn every_corner() -> Shape {
        Shape::new().corners(
            Corners::new()
                .button(Corner::Pill)
                .badge(Corner::Pill)
                .toggle(Corner::Pill)
                .avatar(Corner::Pill)
                .field(Corner::Px(12))
                .nav(Corner::Px(10))
                .card(Corner::Px(16))
                .panel(Corner::Px(0))
                .overlay(Corner::Px(32)),
        )
    }

    fn a_type_scale() -> TypeScale {
        TypeScale::new()
            .page_title(
                TextStyle::px(28)
                    .line(1.15)
                    .weight(600)
                    .tracking(-0.025)
                    .face(Face::Display),
            )
            .brand(TextStyle::px(18).weight(600).tracking(-0.03))
            .card_title(TextStyle::px(15).line(1.4).tracking(-0.01))
            .stat_value(TextStyle::px(22).weight(500).face(Face::Mono))
            .sidebar_user(TextStyle::new().weight(500).tracking(0.0))
    }

    #[test]
    fn every_slot_has_a_unique_name_and_each_entry_a_unique_key() {
        let slots = slots();
        assert_eq!(slots.len(), SLOT_COUNT);
        for (at, slot) in slots.iter().enumerate() {
            assert!(
                !slots[..at].iter().any(|other| other.name() == slot.name()),
                "{}",
                slot.name()
            );
            assert!(GROUPS.contains(&slot.group), "{}", slot.name());
            assert!(
                slot.key.is_ascii_lowercase() && slot.key != UNSET,
                "{}",
                slot.name()
            );
        }
        let shape = every_corner();
        let names: Vec<String> = shape.names().collect();
        assert_eq!(
            names,
            [
                "radius-button",
                "radius-badge",
                "radius-toggle",
                "radius-avatar",
                "radius-field",
                "radius-nav",
                "radius-card",
                "radius-panel",
                "radius-overlay"
            ]
        );
    }

    #[test]
    fn a_shape_writes_its_values_and_reads_them_back() {
        let shape = every_corner().type_scale(a_type_scale());
        let mut css = String::new();
        shape.css(crate::theme::Theme::NAVREE.spec(), &mut css);
        assert!(css.starts_with(";--radius-button:999px;"), "{css}");
        assert!(css.contains(";--radius-card:16px;"), "{css}");
        assert!(css.contains(";--radius-panel:0px;"), "{css}");
        for part in [
            ";--text-page-title-size:28px;--text-page-title-line:1.15;--text-page-title-weight:600;--text-page-title-tracking:-0.025em;--text-page-title-face:var(--font-display,var(--font-sans))",
            ";--text-card-title-line:1.4;",
            ";--text-stat-value-face:var(--font-mono)",
            ";--text-sidebar-user-tracking:0em",
        ] {
            assert!(css.contains(part), "{part}: {css}");
        }
        let mut form = String::new();
        shape.form(&mut form);
        assert!(
            form.starts_with("-caxbxcxdxecfaggh0iw-ta0s3760zd"),
            "{form}"
        );
        let mut back = Shape::new();
        for group in form[1..].split('-') {
            back.read_group(group.chars().next().unwrap(), &group[1..])
                .unwrap();
        }
        assert_eq!(back, shape);
        let mut errors = Vec::new();
        assert_eq!(Shape::from_json(&shape.json(), &mut errors), shape);
        assert!(errors.is_empty(), "{errors:?}");
        let mut nothing = String::new();
        Shape::new().form(&mut nothing);
        assert_eq!(
            nothing, "",
            "the default shape adds nothing to a short form"
        );
    }

    #[test]
    fn a_short_forms_shape_has_one_spelling() {
        for (group, bad) in [
            ('c', ""),
            ('c', "a"),
            ('c', "ay"),
            ('c', "az"),
            ('c', "bxax"),
            ('c', "axax"),
            ('c', "a!"),
            ('c', "jx"),
            ('c', "aX"),
            ('c', "a0b"),
            ('c', "ax-"),
            ('t', "azzzzzzzz"),
            ('t', "a0szzzzzzz"),
            ('t', "a09zzzzzz"),
            ('t', "a0szzzzzx"),
            ('t', "a0szz8zzz"),
            ('t', "q0szzzzzz"),
        ] {
            let mut shape = Shape::new();
            assert_eq!(shape.read_group(group, bad), None, "{group}{bad:?}");
        }
    }

    #[test]
    fn values_out_of_range_are_refused_by_name() {
        let shape = Shape::new()
            .corners(Corners::new().card(Corner::Px(33)).button(Corner::Px(32)))
            .type_scale(
                TypeScale::new()
                    .h1(TextStyle::px(80).line(2.5).weight(650).tracking(0.2))
                    .body(TextStyle::px(9).line(f64::NAN))
                    .label(TextStyle::px(13).line(1.0).tracking(-0.06)),
            );
        let fields: Vec<(String, String)> = shape.errors();
        let at: Vec<&str> = fields.iter().map(|(at, _)| at.as_str()).collect();
        assert_eq!(
            at,
            [
                "radius-card",
                "text-h1-size",
                "text-h1-line",
                "text-h1-weight",
                "text-h1-tracking",
                "text-body-size",
                "text-body-line"
            ]
        );
        assert_eq!(fields[0].1, "A corner takes 0 to 32 px, or a pill.");
        let mut errors = Vec::new();
        let value: Value = serde_json::json!({
            "radius-card": "40px",
            "radius-pill": "pill",
            "radius-nav": 4,
            "text-h1-size": "28",
            "text-h1-line": "1.155",
            "text-h1-face": "serif",
            "text-h1-tracking": "-0.02em",
        });
        let shape = Shape::from_json(&value, &mut errors);
        let mut at: Vec<&str> = errors.iter().map(|(at, _)| at.as_str()).collect();
        at.sort_unstable();
        assert_eq!(
            at,
            [
                "shape.radius-card",
                "shape.radius-nav",
                "shape.radius-pill",
                "shape.text-h1-face",
                "shape.text-h1-line",
                "shape.text-h1-size"
            ]
        );
        assert_eq!(
            shape,
            Shape::new().type_scale(TypeScale::new().h1(TextStyle::new().tracking(-0.02)))
        );
    }

    #[test]
    fn decimals_are_written_short_and_read_strictly() {
        assert_eq!(decimal(115, 2), "1.15");
        assert_eq!(decimal(120, 2), "1.2");
        assert_eq!(decimal(100, 2), "1");
        assert_eq!(decimal(-25, 3), "-0.025");
        assert_eq!(decimal(0, 3), "0");
        assert_eq!(decimal(100, 3), "0.1");
        assert_eq!(parse_decimal("1.15", 2), Some(115));
        assert_eq!(parse_decimal("-0.025", 3), Some(-25));
        assert_eq!(parse_decimal("2", 2), Some(200));
        for bad in ["", ".5", "1.", "1.155", "+1", "1e2", "1,5", "--1", "1.5x"] {
            assert_eq!(parse_decimal(bad, 2), None, "{bad:?}");
        }
    }

    #[test]
    fn the_rust_of_a_shape_calls_its_builders() {
        let shape = Shape::new()
            .corners(Corners::new().button(Corner::Pill).card(Corner::Px(16)))
            .type_scale(
                TypeScale::new()
                    .page_title(TextStyle::px(32).line(1.1).face(Face::Display))
                    .sidebar_user(TextStyle::new().weight(500).tracking(0.0)),
            );
        assert_eq!(
            shape.rust(),
            "Shape::new()\n        .corners(Corners::new().button(Corner::Pill).card(Corner::Px(16)))\n        .type_scale(\n            TypeScale::new()\n                .page_title(TextStyle::px(32).line(1.1).face(Face::Display))\n                .sidebar_user(TextStyle::new().weight(500).tracking(0.0)),\n        )"
        );
        assert_eq!(
            shape.rust_names(),
            [
                "Corner",
                "Corners",
                "Face",
                "TextStyle",
                "TypeScale",
                "Shape"
            ]
        );
        assert!(Shape::new().rust_names().is_empty());
    }

    #[test]
    fn new_sizes_corners_steps_shadows_and_looks_write_and_round_trip() {
        let style = TextStyle::px(15)
            .line(1.3)
            .weight(600)
            .tracking(0.02)
            .face(Face::Mono);
        let shape = Shape::new()
            .corners(
                Corners::new()
                    .toast(Corner::Px(12))
                    .chip(Corner::Pill)
                    .count(Corner::Px(8))
                    .empty_media(Corner::Px(14)),
            )
            .type_scale(
                TypeScale::new()
                    .record_title(style)
                    .toned(style)
                    .required(style)
                    .placeholder(style)
                    .nav_current(style)
                    .sidebar_count(style)
                    .chip(style)
                    .chip_count(style)
                    .inline_link(style)
                    .toast_action(style)
                    .detail_key(style)
                    .detail_value(style)
                    .touch_input(style),
            )
            .sizes(
                Sizes::new()
                    .sidebar(
                        SidebarSizes::new()
                            .rail_width(56)
                            .count_height(18)
                            .rule_dot(2)
                            .rule_gap(5),
                    )
                    .fields(
                        FieldSizes::new()
                            .label_gap(8)
                            .textarea_min_height(96)
                            .touch_height(44),
                    )
                    .topbar(TopbarSizes::new().phone_height(52))
                    .cards(CardSizes::new().record_padding_y(16).record_padding_x(20))
                    .empty(EmptySizes::new().padding_y(40).padding_x(28).media(48))
                    .chips(
                        ChipSizes::new()
                            .height(28)
                            .padding_start(10)
                            .padding_end(12)
                            .gap(6),
                    )
                    .focus_ring_gap(3)
                    .focus_ring_width(2)
                    .focus_halo(4)
                    .stack_gap(16)
                    .stack_inner_gap(4),
            )
            .shadows(
                Shadows::new()
                    .raised(Shadow::new().layer(0, 1, 2, 0, (Rgb::BLACK, 8), (Rgb::BLACK, 40)))
                    .floating(
                        Shadow::new()
                            .layer(0, 2, 4, 0, (Rgb::hex(0x0a0e0c), 6), (Rgb::BLACK, 30))
                            .layer(0, 16, 40, -12, (Rgb::hex(0x0a0e0c), 16), (Rgb::BLACK, 60)),
                    )
                    .card(Shadow::new().layer(0, 1, 3, 0, (Rgb::BLACK, 5), (Rgb::BLACK, 5))),
            )
            .looks(
                Looks::new()
                    .button_focus(ButtonFocusLook::Ring)
                    .field_focus(FieldFocusLook::Halo)
                    .cards(CardLook::Raised)
                    .toast(ToastLook::Floating)
                    .toast_action(ToastActionLook::Link)
                    .empty(EmptyLook::Plain)
                    .group_label(GroupLabelLook::Dotted)
                    .sidebar_count(SidebarCountLook::Chip)
                    .nav_current(NavCurrentLook::Flat)
                    .fact_label(FactLabelLook::AsWritten),
            );
        assert!(shape.errors().is_empty(), "{:?}", shape.errors());
        let mut css = String::new();
        shape.css(crate::theme::Theme::NAVREE.spec(), &mut css);
        for decl in [
            ";--radius-toast:12px",
            ";--radius-chip:999px",
            ";--radius-count:8px",
            ";--radius-empty-media:14px",
            ";--text-record-title-size:15px",
            ";--text-toned-weight:600",
            ";--text-required-weight:600",
            ";--text-placeholder-weight:600",
            ";--text-nav-current-weight:600",
            ";--text-sidebar-count-size:15px",
            ";--text-chip-size:15px",
            ";--text-chip-count-weight:600",
            ";--text-inline-link-size:15px",
            ";--text-toast-action-size:15px",
            ";--text-detail-key-size:15px",
            ";--text-detail-value-size:15px",
            ";--text-touch-input-size:15px",
            ";--sidebar-w-icon:56px",
            ";--sidebar-count-h:18px",
            ";--sidebar-rule-dot:2px",
            ";--sidebar-rule-gap:5px",
            ";--field-gap:8px",
            ";--textarea-min-h:96px",
            ";--field-touch-h:44px",
            ";--topbar-h-phone:52px",
            ";--focus-ring-gap:3px",
            ";--focus-ring-w:2px",
            ";--focus-halo-w:4px",
            ";--record-py:16px",
            ";--record-px:20px",
            ";--empty-py:40px",
            ";--empty-px:28px",
            ";--empty-media-size:48px",
            ";--chip-h:28px",
            ";--chip-ps:10px",
            ";--chip-pe:12px",
            ";--chip-gap:6px",
            ";--kv-stack-gap:16px",
            ";--kv-stack-inner:4px",
            ";--shadow-raised:0 1px 2px light-dark(rgb(0 0 0/8%),rgb(0 0 0/40%))",
            ";--shadow-floating:0 2px 4px light-dark(rgb(10 14 12/6%),rgb(0 0 0/30%)),0 16px 40px -12px light-dark(rgb(10 14 12/16%),rgb(0 0 0/60%))",
            ";--shadow-card:0 1px 3px rgb(0 0 0/5%)",
            ";--btn-focus-outline:none;",
            ";--field-focus-outline:none;",
            ";--card-shadow:var(--shadow-card,var(--shadow-raised))",
            ";--toast-shadow:var(--shadow-floating)",
            ";--toast-action-fg:var(--link,var(--fg))",
            ";--empty-border:0",
            ";--nav-rule-content:\"\"",
            ";--nav-count-display:inline-flex",
            ";--nav-current-shadow:none",
            ";--fact-label-case:none",
        ] {
            assert!(css.contains(decl), "missing {decl} in {css}");
        }
        // `sidebar-w-icon` is layered in `tokens.css`, so it must not be reset to `initial`.
        let names: Vec<String> = shape.names().collect();
        assert!(!names.contains(&"sidebar-w-icon".to_owned()), "{names:?}");
        assert!(names.contains(&"field-touch-h".to_owned()), "{names:?}");
        assert!(names.contains(&"shadow-card".to_owned()), "{names:?}");
        assert!(names.contains(&"card-shadow".to_owned()), "{names:?}");

        // Short-form round trip.
        let mut form = String::new();
        shape.form(&mut form);
        assert!(form.contains("-b"), "{form}");
        assert!(form.contains("-w"), "{form}");
        assert!(form.contains("-l"), "{form}");
        let mut back = Shape::new();
        for group in form[1..].split('-') {
            back.read_group(group.chars().next().unwrap(), &group[1..])
                .unwrap_or_else(|| panic!("group {group:?} failed"));
        }
        assert_eq!(back, shape);

        // JSON round trip.
        let mut errors = Vec::new();
        assert_eq!(Shape::from_json(&shape.json(), &mut errors), shape);
        assert!(errors.is_empty(), "{errors:?}");

        // Rust export names every new builder and enum.
        let rust = shape.rust();
        for snippet in [
            ".empty(EmptySizes::new().padding_y(40).padding_x(28).media(48))",
            ".chips(ChipSizes::new().height(28).padding_start(10).padding_end(12).gap(6))",
            ".shadows(",
            "Shadow::new().layer(0, 1, 2, 0, (rgb(0x000000), 8), (rgb(0x000000), 40))",
            ".looks(",
            ".button_focus(ButtonFocusLook::Ring)",
            ".field_focus(FieldFocusLook::Halo)",
            ".fact_label(FactLabelLook::AsWritten)",
        ] {
            assert!(rust.contains(snippet), "missing {snippet} in {rust}");
        }
        let rust_names = shape.rust_names();
        for name in [
            "EmptySizes",
            "ChipSizes",
            "Shadow",
            "Shadows",
            "Looks",
            "ButtonFocusLook",
            "FieldFocusLook",
            "CardLook",
            "ToastLook",
            "ToastActionLook",
            "EmptyLook",
            "GroupLabelLook",
            "SidebarCountLook",
            "NavCurrentLook",
            "FactLabelLook",
        ] {
            assert!(
                rust_names.contains(&name),
                "missing {name} in {rust_names:?}"
            );
        }
    }

    #[test]
    fn shadows_override_elevation_without_duplicates_and_refuse_bad_values() {
        let shape = Shape::new().elevation(Elevation::Soft).shadows(
            Shadows::new().raised(Shadow::new().layer(
                0,
                2,
                4,
                0,
                (Rgb::BLACK, 12),
                (Rgb::BLACK, 45),
            )),
        );
        let mut css = String::new();
        shape.css(crate::theme::Theme::NAVREE.spec(), &mut css);
        assert_eq!(css.matches("--shadow-raised:").count(), 1, "{css}");
        assert_eq!(css.matches("--shadow-floating:").count(), 1, "{css}");
        assert!(
            css.contains("--shadow-raised:0 2px 4px light-dark(rgb(0 0 0/12%),rgb(0 0 0/45%))"),
            "{css}"
        );
        let names: Vec<String> = shape.names().collect();
        assert_eq!(
            names.iter().filter(|n| *n == "shadow-raised").count(),
            1,
            "{names:?}"
        );
        assert_eq!(
            names.iter().filter(|n| *n == "shadow-floating").count(),
            1,
            "{names:?}"
        );

        let bad = Shape::new()
            .sizes(
                Sizes::new()
                    .sidebar(
                        SidebarSizes::new()
                            .rail_width(20)
                            .count_height(40)
                            .rule_dot(0)
                            .rule_gap(20),
                    )
                    .fields(
                        FieldSizes::new()
                            .label_gap(40)
                            .textarea_min_height(10)
                            .touch_height(80),
                    )
                    .topbar(TopbarSizes::new().phone_height(10))
                    .cards(CardSizes::new().record_padding_y(80).record_padding_x(80))
                    .empty(EmptySizes::new().padding_y(200).padding_x(200).media(10))
                    .chips(
                        ChipSizes::new()
                            .height(10)
                            .padding_start(40)
                            .padding_end(40)
                            .gap(40),
                    )
                    .focus_ring_gap(10)
                    .focus_ring_width(0)
                    .focus_halo(0)
                    .stack_gap(80)
                    .stack_inner_gap(40),
            )
            .shadows(
                Shadows::new()
                    .raised(Shadow::new().layer(
                        40,
                        70,
                        100,
                        -40,
                        (Rgb::BLACK, 101),
                        (Rgb::BLACK, 0),
                    ))
                    .card(
                        Shadow::new()
                            .layer(0, 1, 2, 0, (Rgb::BLACK, 10), (Rgb::BLACK, 20))
                            .layer(0, 2, 4, 0, (Rgb::BLACK, 10), (Rgb::BLACK, 20))
                            .layer(0, 4, 8, 0, (Rgb::BLACK, 10), (Rgb::BLACK, 20)),
                    ),
            );
        let errs = bad.errors();
        let names: Vec<&str> = errs.iter().map(|(at, _)| at.as_str()).collect();
        for expected in [
            "sidebar-w-icon",
            "sidebar-count-h",
            "sidebar-rule-dot",
            "sidebar-rule-gap",
            "field-gap",
            "textarea-min-h",
            "field-touch-h",
            "topbar-h-phone",
            "focus-ring-gap",
            "focus-ring-w",
            "focus-halo-w",
            "record-py",
            "record-px",
            "empty-py",
            "empty-px",
            "empty-media-size",
            "chip-h",
            "chip-ps",
            "chip-pe",
            "chip-gap",
            "kv-stack-gap",
            "kv-stack-inner",
            "shadow-raised",
            "shadow-card",
        ] {
            assert!(names.contains(&expected), "missing {expected} in {names:?}");
        }
        assert!(
            errs.iter()
                .any(|(at, msg)| at == "shadow-card" && msg.contains("at most two layers")),
            "{errs:?}"
        );
    }

    #[test]
    fn shadow_and_look_short_forms_have_one_spelling() {
        let mut max_shadows = String::new();
        // The longest: both layers with a dark geometry of their own, each packed in five
        // characters after the layer, and the character before each layer.
        let two = Shadow::new()
            .inset_layer(-32, 64, 96, 32, (Rgb::WHITE, 100), (Rgb::BLACK, 100))
            .dark_inset_geometry(32, 64, 96, 32)
            .layer(32, -32, 0, -32, (Rgb::BLACK, 0), (Rgb::WHITE, 50))
            .dark_geometry(-32, -32, 0, -32);
        Shadows::new()
            .raised(two)
            .floating(two)
            .card(two)
            .scrim((Rgb::BLACK, 55), (Rgb::WHITE, 64))
            .form(&mut max_shadows);
        assert_eq!(max_shadows.len(), Shadows::FORM_MOST);

        let mut max_looks = String::new();
        Looks::new()
            .button_focus(ButtonFocusLook::Halo)
            .field_focus(FieldFocusLook::Ring)
            .cards(CardLook::Raised)
            .toast(ToastLook::Floating)
            .toast_action(ToastActionLook::Link)
            .empty(EmptyLook::Plain)
            .group_label(GroupLabelLook::Rule)
            .sidebar_count(SidebarCountLook::Chip)
            .nav_current(NavCurrentLook::Flat)
            .fact_label(FactLabelLook::AsWritten)
            .form(&mut max_looks);
        assert_eq!(max_looks.len(), Looks::FORM_MOST);

        for (group, bad) in [
            ('l', ""),
            ('l', "a"),
            ('l', "aa"),
            ('l', "ad"),
            ('l', "cbab"),
            ('l', "abab"),
            ('l', "kb"),
            ('l', "aB"),
            ('w', ""),
            ('w', "a0"),
            ('w', "a3"),
            ('w', "e1000000000000000000000000"),
            ('w', "d000000000000000"),
            ('w', "d0000002t00000000"),
            ('w', "d0000000000000000a10w0w000w0000000000000000"),
            ('w', "a11t0w000w0000000000000000"),
            ('w', "a10w0w2p0w0000000000000000"),
            ('w', "a10w0w000w0000002t00000000"),
            ('w', "a10w0w000w000000000000000"),
            ('w', "a10w0w000wABCDEF0800000008"),
            // Counted as having an inset layer or a dark geometry, with neither.
            ('w', "a300w0w000w0000000000000000"),
            // A dark inset geometry flag without the geometry it marks.
            ('w', "a340w0w000w0000000000000000"),
            // A dark geometry past the packed range, and one cut short.
            ('w', "a320w0w000w0000000000000000zzzzz"),
            ('w', "a320w0w000w00000000000000000000"),
            ('b', ""),
            // The first key past the group's sizes.
            ('b', "y010"),
        ] {
            let mut shape = Shape::new();
            assert_eq!(shape.read_group(group, bad), None, "{group}{bad:?}");
        }
    }

    #[test]
    fn line_height_in_px_round_trips_through_css_json_short_form_and_rust() {
        let shape = Shape::new().type_scale(
            TypeScale::new()
                .body(TextStyle::px(14).line_px(20))
                .page_title(TextStyle::px(20).line_px(28))
                .card_title(TextStyle::px(15).line(1.33)),
        );
        assert!(shape.errors().is_empty(), "{:?}", shape.errors());

        let mut css = String::new();
        shape.css(crate::theme::Theme::NAVREE.spec(), &mut css);
        assert!(css.contains("--text-body-line:20px"), "{css}");
        assert!(css.contains("--text-page-title-line:28px"), "{css}");
        assert!(css.contains("--text-card-title-line:1.33"), "{css}");

        let rust = shape.rust();
        assert!(rust.contains("TextStyle::px(14).line_px(20)"), "{rust}");
        assert!(rust.contains("TextStyle::px(20).line_px(28)"), "{rust}");
        assert!(rust.contains("TextStyle::px(15).line(1.33)"), "{rust}");

        let json = shape.json();
        assert_eq!(json["text-body-line"], Value::String("20px".to_owned()));
        assert_eq!(
            json["text-page-title-line"],
            Value::String("28px".to_owned())
        );
        assert_eq!(
            json["text-card-title-line"],
            Value::String("1.33".to_owned())
        );

        let mut errors = Vec::new();
        assert_eq!(Shape::from_json(&json, &mut errors), shape);
        assert!(errors.is_empty(), "{errors:?}");

        let mut form = String::new();
        shape.form(&mut form);
        let mut from_form = Shape::new();
        for group in form[1..].split('-') {
            from_form
                .read_group(group.chars().next().unwrap(), &group[1..])
                .unwrap();
        }
        assert_eq!(from_form, shape);

        // Out-of-range ratios and px values are refused without colliding.
        assert!(
            !Shape::new()
                .type_scale(TypeScale::new().body(TextStyle::px(14).line(10.2)))
                .errors()
                .is_empty()
        );
        assert!(
            !Shape::new()
                .type_scale(TypeScale::new().body(TextStyle::px(14).line_px(9)))
                .errors()
                .is_empty()
        );
        assert!(
            !Shape::new()
                .type_scale(TypeScale::new().body(TextStyle::px(14).line_px(121)))
                .errors()
                .is_empty()
        );
    }

    #[test]
    fn scrim_round_trips_through_css_json_short_form_and_rust() {
        let shape =
            Shape::new().shadows(Shadows::new().scrim((Rgb::BLACK, 55), (Rgb::hex(0x050409), 64)));
        assert!(shape.errors().is_empty(), "{:?}", shape.errors());

        let mut css = String::new();
        shape.css(crate::theme::Theme::NAVREE.spec(), &mut css);
        assert!(
            css.contains("--scrim:light-dark(rgb(0 0 0/55%),rgb(5 4 9/64%))"),
            "{css}"
        );

        let rust = shape.rust();
        assert!(
            rust.contains(".scrim((rgb(0x000000), 55), (rgb(0x050409), 64))"),
            "{rust}"
        );

        let json = shape.json();
        assert_eq!(json["scrim"]["light"]["colour"], "#000000");
        assert_eq!(json["scrim"]["light"]["alpha"], 55);
        assert_eq!(json["scrim"]["dark"]["colour"], "#050409");
        assert_eq!(json["scrim"]["dark"]["alpha"], 64);

        let mut errors = Vec::new();
        assert_eq!(Shape::from_json(&json, &mut errors), shape);
        assert!(errors.is_empty(), "{errors:?}");

        let mut form = String::new();
        shape.form(&mut form);
        let mut from_form = Shape::new();
        for group in form[1..].split('-') {
            from_form
                .read_group(group.chars().next().unwrap(), &group[1..])
                .unwrap();
        }
        assert_eq!(from_form, shape);

        // Alpha > 100 is refused.
        assert!(
            !Shape::new()
                .shadows(Shadows::new().scrim((Rgb::BLACK, 101), (Rgb::BLACK, 64)))
                .errors()
                .is_empty()
        );
    }
}
