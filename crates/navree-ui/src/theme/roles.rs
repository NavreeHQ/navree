//! Colour roles beyond the 31 tokens: [`Roles`], [`Inverse`], the grouped part-role builders
//! ([`ButtonRoles`], [`FieldRoles`], [`TableRoles`], [`ShellRoles`], [`FeedbackRoles`],
//! [`ChipRoles`], [`TextRoles`] and the others) and [`Tones`](super::Tones).
//!
//! A palette can't gain a token in 1.x: apps build it from an array of 31 colours, and the
//! Rust export writes it so. One token paints several things (`ink-1` paints cards, inputs,
//! the sidebar and a table's header), so a theme couldn't make its cards white and its
//! sidebar off-white. A role is a colour for one of those things, in both palettes, that a
//! theme of your own carries beside its spec ([`Theme::with_roles`](super::Theme::with_roles)).
//! The stylesheet reads each with today's value behind it, and a theme's stylesheet writes it
//! only when it is set, so a theme without roles draws what it did before.
//!
//! The original token-standing roles are checked as their tokens are: every text pair the
//! components draw with the token is measured again with the role in its place, with each
//! other role that could sit beside it, in both palettes. The navigation text roles, `link`,
//! the grouped part roles and tones are checked only in the exact pairs they are drawn in
//! (4.5:1 for text, 3:1 for graphics and disabled text; decorative lines need none). A theme
//! whose role fails a pair is refused by the role's name.
//!
//! The inverse surface ([`Inverse`]) is a part of a page drawn in the theme's other palette: a
//! dark card on a light page, a light one on a dark page. The stylesheet flips the colour
//! scheme of an element marked `data-inverse`, so every token in it reads its other value
//! and any part inside reads, with no work of its own; a theme's `Inverse` then sets the
//! surface, the lines and the text there to colours of its own, checked against every pair
//! like a palette.

use std::fmt::Write as _;

use serde_json::{Map, Value};

use super::fields::{Entry, ThemeFieldGroup, ThemeFieldKind};
use super::pairs::{self, PairKind};
use super::tones::{Tones, read_json_pair};
use super::{Palette, Rgb, Side, ThemeSpec, Token};

/// A colour in each palette: the one a page in light mode shows, then dark.
pub(crate) type Pair = (Rgb, Rgb);

/// The key the tones are stored under, beside the roles.
const TONES_KEY: &str = "tones";

/// How many roles live in the `-r` segment: the plain ones (including `link` and `nav-icon`),
/// then the inverse surface's five parts. A key stays with its role, so a role added later
/// takes the next key, not the next place: the short form lists the roles by key.
const ROLES: usize = 17;

/// Where the inverse surface's parts start in [`TABLE`].
const INVERSE: usize = 12;

/// Indices into [`TABLE`] for roles referenced by name.
const CARD: usize = 0;
const FIELD: usize = 1;
const SHELL_MUTED: usize = 3;
const NAV_FG: usize = 7;
const NAV_FG_CURRENT: usize = 8;
const LINK: usize = 10;
const NAV_ICON: usize = 11;

/// One role in the `-r` segment.
struct Role {
    /// The custom property, without `--`: also its name in a stored theme and in errors.
    name: &'static str,
    /// The token the stylesheet reads behind it, which legacy roles are checked as. The inverse
    /// surface's parts set several tokens in their scope ([`inverse_tokens`]).
    stands_for: Token,
    /// Its letter in the `-r` short-form segment.
    key: char,
    /// The builder method that sets it, for the Rust export.
    method: &'static str,
    /// Whether it paints a mark that carries no meaning of its own (a separator), which no
    /// contrast rule applies to.
    decorative: bool,
    /// Whether it is checked only in its declared pairs rather than every pair of `stands_for`.
    declared: bool,
}

const fn role(name: &'static str, stands_for: Token, key: char, method: &'static str) -> Role {
    Role {
        name,
        stands_for,
        key,
        method,
        decorative: false,
        declared: false,
    }
}

const fn decorative(mut role: Role) -> Role {
    role.decorative = true;
    role
}

const fn declared(mut role: Role) -> Role {
    role.declared = true;
    role
}

/// Every `-r` role, in the order a sheet writes them.
const TABLE: [Role; ROLES] = [
    role("card", Token::Ink1, 'a', "card"),
    role("field", Token::Ink1, 'b', "field"),
    role("ghost-fg", Token::Fg2, 'c', "ghost_text"),
    role("shell-muted", Token::Fg3, 'd', "shell_muted"),
    role("segment-track", Token::Ink2, 'e', "segment_track"),
    role("segment-on", Token::Ink3, 'f', "segment_on"),
    role("row-selected", Token::Ink3, 'g', "selected_row"),
    declared(role("nav-fg", Token::Fg2, 'm', "nav_text")),
    declared(role("nav-fg-current", Token::Fg, 'n', "nav_text_current")),
    decorative(role("crumb-sep", Token::Fg3, 'o', "breadcrumb_separator")),
    declared(role("link", Token::Fg, 'p', "link")),
    declared(role("nav-icon", Token::Fg2, 'q', "nav_icon")),
    role("inverse", Token::Ink1, 'h', "surface"),
    role("inverse-raised", Token::Ink2, 'i', "raised"),
    role("inverse-line", Token::Line, 'j', "line"),
    role("inverse-fg", Token::Fg, 'k', "text"),
    role("inverse-fg-2", Token::Fg2, 'l', "muted"),
];

/// The tokens a role sets inside the inverse surface: the inverse parts' own, then the
/// plain roles the surface takes over. Index by [`TABLE`].
fn inverse_tokens(at: usize) -> (&'static [Token], &'static [usize]) {
    match at.checked_sub(INVERSE) {
        // The surface: the page and cards, the text on the accent, cards and fields.
        Some(0) => (
            &[Token::Ink0, Token::Ink1, Token::AccentInk],
            &[CARD, FIELD],
        ),
        // Raised: hover and selected, the segment's track and chosen tab, a selected row.
        Some(1) => (&[Token::Ink2, Token::Ink3], &[4, 5, 6]),
        Some(2) => (&[Token::Line, Token::Line2], &[]),
        // The text, and the accent: on a dark card the primary button is the text's colour.
        Some(3) => (
            &[
                Token::Fg,
                Token::Fg1,
                Token::Accent,
                Token::AccentText,
                Token::Ring,
            ],
            &[2, NAV_FG_CURRENT],
        ),
        Some(4) => (&[Token::Fg2, Token::Fg3], &[SHELL_MUTED, NAV_FG, NAV_ICON]),
        _ => (&[], &[]),
    }
}

/// How many grouped part roles live in the `-p` segment.
const PART_ROLES: usize = 93;

/// Start index and length of each part-role group inside `Roles::parts`.
const BUTTONS_AT: usize = 0;
const BUTTONS_LEN: usize = 17;
const FIELDS_AT: usize = BUTTONS_AT + BUTTONS_LEN;
const FIELDS_LEN: usize = 10;
const TABLES_AT: usize = FIELDS_AT + FIELDS_LEN;
const TABLES_LEN: usize = 2;
const SHELL_AT: usize = TABLES_AT + TABLES_LEN;
const SHELL_LEN: usize = 7;
const FEEDBACK_AT: usize = SHELL_AT + SHELL_LEN;
const FEEDBACK_LEN: usize = 7;
const CHIPS_AT: usize = FEEDBACK_AT + FEEDBACK_LEN;
const CHIPS_LEN: usize = 9;
// A record page's parts and the tabs' (groups `h` and `q` of the short form).
const RECORD_AT: usize = CHIPS_AT + CHIPS_LEN;
const RECORD_LEN: usize = 9;
const TABS_AT: usize = RECORD_AT + RECORD_LEN;
const TABS_LEN: usize = 9;
const RECORD_STEPS: usize = RECORD_AT + 2;
const RECORD_META: usize = RECORD_AT + 3;
const TAB_FG: usize = TABS_AT;
const TAB_HOVER_FG: usize = TABS_AT + 1;
const TAB_CURRENT_FG: usize = TABS_AT + 2;
const TAB_COUNT: usize = TABS_AT + 5;
const TAB_COUNT_FG: usize = TABS_AT + 6;
const TAB_CURRENT_COUNT: usize = TABS_AT + 7;
const TAB_CURRENT_COUNT_FG: usize = TABS_AT + 8;
// The activity stream's parts and the composer's (groups `a` and `m` of the short form).
const ACTIVITY_AT: usize = TABS_AT + TABS_LEN;
const ACTIVITY_LEN: usize = 15;
const COMPOSER_AT: usize = ACTIVITY_AT + ACTIVITY_LEN;
const COMPOSER_LEN: usize = 7;
// Text's own parts (group `x` of the short form).
const TEXT_AT: usize = COMPOSER_AT + COMPOSER_LEN;
const TEXT_LEN: usize = 1;

/// Indices into [`PART_TABLE`] for declared contrast checks.
const BTN_FILL: usize = BUTTONS_AT;
const BTN_FG: usize = BUTTONS_AT + 2;
const BTN_HOVER: usize = BUTTONS_AT + 3;
const BTN_ACTIVE: usize = BUTTONS_AT + 5;
const BTN_ACTIVE_FG: usize = BUTTONS_AT + 7;
const BTN_PRIMARY_HOVER: usize = BUTTONS_AT + 8;
const BTN_PRIMARY_ACTIVE: usize = BUTTONS_AT + 9;
const BTN_OUTLINE_FILL: usize = BUTTONS_AT + 11;
const BTN_OUTLINE_FG: usize = BUTTONS_AT + 12;
const BTN_OUTLINE_HOVER: usize = BUTTONS_AT + 13;
const BTN_DESTRUCTIVE_FILL: usize = BUTTONS_AT + 14;
const BTN_DESTRUCTIVE_FG: usize = BUTTONS_AT + 15;
const BTN_DESTRUCTIVE_HOVER: usize = BUTTONS_AT + 16;

const FIELD_PLACEHOLDER: usize = FIELDS_AT;
const FIELD_REQUIRED: usize = FIELDS_AT + 1;
const FIELD_INVALID_LINE: usize = FIELDS_AT + 4;
const FIELD_READONLY: usize = FIELDS_AT + 6;
const FIELD_DISABLED: usize = FIELDS_AT + 7;
const FIELD_DISABLED_LINE: usize = FIELDS_AT + 8;
const FIELD_DISABLED_FG: usize = FIELDS_AT + 9;

const TABLE_HEAD: usize = TABLES_AT;
const TABLE_HEAD_FG: usize = TABLES_AT + 1;

const NAV_LABEL: usize = SHELL_AT + 1;
const NAV_CURRENT: usize = SHELL_AT + 3;
const NAV_COUNT: usize = SHELL_AT + 4;
const NAV_COUNT_FG: usize = SHELL_AT + 5;

const TOAST: usize = FEEDBACK_AT;
const EMPTY_MEDIA: usize = FEEDBACK_AT + 1;
const EMPTY_MEDIA_FG: usize = FEEDBACK_AT + 2;
const ALERT_FILL: usize = FEEDBACK_AT + 4;
const ALERT_TITLE_FG: usize = FEEDBACK_AT + 6;

const CHIP_FILL: usize = CHIPS_AT;
const CHIP_FG: usize = CHIPS_AT + 2;
const CHIP_COUNT: usize = CHIPS_AT + 3;
const CHIP_CURRENT: usize = CHIPS_AT + 4;
const CHIP_CURRENT_COUNT: usize = CHIPS_AT + 6;
const CHIP_CHECK: usize = CHIPS_AT + 7;
const CHIP_CURRENT_FG: usize = CHIPS_AT + 8;

const RADIAL_FG: usize = RECORD_AT + 8;
const STRONG_FG: usize = TEXT_AT;

const ACTIVITY_CARD: usize = ACTIVITY_AT;
const ACTIVITY_ACTOR: usize = ACTIVITY_AT + 2;
const ACTIVITY_TEXT: usize = ACTIVITY_AT + 3;
const ACTIVITY_META: usize = ACTIVITY_AT + 4;
const ACTIVITY_TIME: usize = ACTIVITY_AT + 5;
const ACTIVITY_INSET: usize = ACTIVITY_AT + 6;
const ACTIVITY_TRACK: usize = ACTIVITY_AT + 7;
const ACTIVITY_TRACK_FILL: usize = ACTIVITY_AT + 8;
const ACTIVITY_PLAY: usize = ACTIVITY_AT + 11;
const ACTIVITY_PLAY_FG: usize = ACTIVITY_AT + 12;
const DIVIDER_FG: usize = ACTIVITY_AT + 14;

const COMPOSER_FILL: usize = COMPOSER_AT;
const COMPOSER_KIND_FG: usize = COMPOSER_AT + 2;
const COMPOSER_KIND_ICON: usize = COMPOSER_AT + 3;
const COMPOSER_KIND_CURRENT: usize = COMPOSER_AT + 4;
const COMPOSER_KIND_CURRENT_FG: usize = COMPOSER_AT + 5;

/// One grouped part role in the `-p` segment.
struct PartRole {
    /// Custom property name without `--`, also used in JSON (`roles.<name>`) and errors.
    name: &'static str,
    /// Two-letter key in `-p`: group letter then role letter.
    group: char,
    key: char,
    /// Builder method on its group struct, for Rust export.
    method: &'static str,
}

const fn part(name: &'static str, group: char, key: char, method: &'static str) -> PartRole {
    PartRole {
        name,
        group,
        key,
        method,
    }
}

/// Every grouped part role, in the order a sheet, JSON and Rust export write them.
const PART_TABLE: [PartRole; PART_ROLES] = [
    // Buttons (group 'b')
    part("button", 'b', 'a', "fill"),
    part("button-line", 'b', 'b', "line"),
    part("button-fg", 'b', 'c', "text"),
    part("button-hover", 'b', 'd', "hover_fill"),
    part("button-hover-line", 'b', 'e', "hover_line"),
    part("button-active", 'b', 'f', "active_fill"),
    part("button-active-line", 'b', 'g', "active_line"),
    part("button-active-fg", 'b', 'h', "active_text"),
    part("primary-hover", 'b', 'i', "primary_hover"),
    part("primary-active", 'b', 'j', "primary_active"),
    part("outline-line", 'b', 'k', "outline_line"),
    part("outline", 'b', 'l', "outline_fill"),
    part("outline-fg", 'b', 'm', "outline_text"),
    part("outline-hover", 'b', 'n', "outline_hover_fill"),
    part("destructive", 'b', 'o', "destructive_fill"),
    part("destructive-fg", 'b', 'p', "destructive_text"),
    part("destructive-hover", 'b', 'q', "destructive_hover_fill"),
    // Fields (group 'f')
    part("placeholder", 'f', 'a', "placeholder"),
    part("field-required", 'f', 'b', "required"),
    part("field-focus-line", 'f', 'c', "focus_line"),
    part("focus-halo", 'f', 'd', "focus_halo"),
    part("invalid-line", 'f', 'e', "invalid_line"),
    part("invalid-ring", 'f', 'f', "invalid_ring"),
    part("field-readonly", 'f', 'g', "readonly_fill"),
    part("field-disabled", 'f', 'h', "disabled_fill"),
    part("field-disabled-line", 'f', 'i', "disabled_line"),
    part("field-disabled-fg", 'f', 'j', "disabled_text"),
    // Tables (group 't')
    part("table-head", 't', 'a', "head_fill"),
    part("table-head-fg", 't', 'b', "head_text"),
    // Shell (group 's')
    part("sidebar-line", 's', 'a', "sidebar_line"),
    part("nav-label", 's', 'b', "group_label"),
    part("nav-rule", 's', 'c', "group_rule"),
    part("nav-current", 's', 'd', "current_fill"),
    part("nav-count", 's', 'e', "count_fill"),
    part("nav-count-fg", 's', 'f', "count_text"),
    part("record-line", 's', 'g', "record_line"),
    // Feedback (group 'k')
    part("toast", 'k', 'a', "toast_fill"),
    part("empty-media", 'k', 'b', "empty_media_fill"),
    part("empty-media-fg", 'k', 'c', "empty_media_text"),
    part("empty-media-line", 'k', 'd', "empty_media_line"),
    part("alert", 'k', 'e', "alert_fill"),
    part("alert-line", 'k', 'f', "alert_line"),
    part("alert-title-fg", 'k', 'g', "alert_title_text"),
    // Chips (group 'c')
    part("chip", 'c', 'a', "fill"),
    part("chip-line", 'c', 'b', "line"),
    part("chip-fg", 'c', 'c', "text"),
    part("chip-count", 'c', 'd', "count"),
    part("chip-current", 'c', 'e', "current_fill"),
    part("chip-current-line", 'c', 'f', "current_line"),
    part("chip-current-count", 'c', 'g', "current_count"),
    part("chip-check", 'c', 'h', "check"),
    part("chip-current-fg", 'c', 'i', "current_text"),
    // A record page (group 'h')
    part("avatar-ring", 'h', 'a', "avatar_ring"),
    part("success-mark", 'h', 'b', "success_mark"),
    part("record-steps", 'h', 'c', "steps_fill"),
    part("record-meta", 'h', 'd', "fact_text"),
    part("record-meta-icon", 'h', 'e', "fact_icon"),
    part("pip-lit", 'h', 'f', "pip_lit"),
    part("pip-empty", 'h', 'g', "pip_empty"),
    part("callout-line", 'h', 'h', "callout_line"),
    part("radial-fg", 'h', 'i', "radial_text"),
    // Tabs (group 'q')
    part("tab-fg", 'q', 'a', "text"),
    part("tab-hover-fg", 'q', 'b', "hover_text"),
    part("tab-current-fg", 'q', 'c', "current_text"),
    part("tab-line", 'q', 'd', "current_line"),
    part("tab-hover-line", 'q', 'e', "hover_line"),
    part("tab-count", 'q', 'f', "count_fill"),
    part("tab-count-fg", 'q', 'g', "count_text"),
    part("tab-current-count", 'q', 'h', "current_count_fill"),
    part("tab-current-count-fg", 'q', 'i', "current_count_text"),
    // Activity (group 'a')
    part("activity-card", 'a', 'a', "card_fill"),
    part("activity-card-line", 'a', 'b', "card_line"),
    part("activity-actor", 'a', 'c', "actor"),
    part("activity-text", 'a', 'd', "text"),
    part("activity-meta", 'a', 'e', "meta"),
    part("activity-time", 'a', 'f', "time"),
    part("activity-inset", 'a', 'g', "inset_fill"),
    part("activity-track", 'a', 'h', "track"),
    part("activity-track-fill", 'a', 'i', "track_fill"),
    part("activity-files-line", 'a', 'j', "files_line"),
    part("activity-file-hover", 'a', 'k', "file_hover"),
    part("activity-play", 'a', 'l', "play_fill"),
    part("activity-play-fg", 'a', 'm', "play_text"),
    part("divider-line", 'a', 'n', "divider_line"),
    part("divider-fg", 'a', 'o', "divider_text"),
    // Composer (group 'm')
    part("composer", 'm', 'a', "fill"),
    part("composer-line", 'm', 'b', "line"),
    part("composer-kind-fg", 'm', 'c', "kind_text"),
    part("composer-kind-icon", 'm', 'd', "kind_icon"),
    part("composer-kind-current", 'm', 'e', "current_mark"),
    part("composer-kind-current-fg", 'm', 'f', "current_text"),
    part("composer-kind-locked-fg", 'm', 'g', "locked_text"),
    // Text (group 'x')
    part("strong-fg", 'x', 'a', "strong"),
];

/// Each part-role group's slice in [`PART_TABLE`], Rust type name and [`Roles`] method.
const PART_GROUPS: [(usize, usize, &str, &str); 11] = [
    (BUTTONS_AT, BUTTONS_LEN, "ButtonRoles", "buttons"),
    (FIELDS_AT, FIELDS_LEN, "FieldRoles", "fields"),
    (TABLES_AT, TABLES_LEN, "TableRoles", "tables"),
    (SHELL_AT, SHELL_LEN, "ShellRoles", "shell"),
    (FEEDBACK_AT, FEEDBACK_LEN, "FeedbackRoles", "feedback"),
    (CHIPS_AT, CHIPS_LEN, "ChipRoles", "chips"),
    (RECORD_AT, RECORD_LEN, "RecordRoles", "record"),
    (TABS_AT, TABS_LEN, "TabRoles", "tabs"),
    (ACTIVITY_AT, ACTIVITY_LEN, "ActivityRoles", "activity"),
    (COMPOSER_AT, COMPOSER_LEN, "ComposerRoles", "composer"),
    (TEXT_AT, TEXT_LEN, "TextRoles", "text"),
];

/// The colours of the inverse surface: a part of a page drawn on the theme's other palette,
/// such as a dark card on a light page. Each part you don't set stays the other palette's.
/// Each colour is given for a page in light mode, then in dark mode: `surface(#0a0a0a,
/// #eaeae7)` is a near-black card on a light page and a near-white one on a dark page.
///
/// ```
/// use navree_ui::theme::{Inverse, Rgb};
///
/// let inverse = Inverse::new()
///     .surface(Rgb::hex(0x0a0a0a), Rgb::hex(0xeaeae7))
///     .text(Rgb::hex(0xffffff), Rgb::hex(0x0a0a0a))
///     .muted(Rgb::hex(0xb5b5b0), Rgb::hex(0x3d3d3a));
/// assert!(!inverse.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Inverse([Option<Pair>; ROLES - INVERSE]);

impl Inverse {
    /// Every part the other palette's.
    pub const fn new() -> Self {
        Self([None; ROLES - INVERSE])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// The surface: its page and cards, its fields, and the text on its accent.
    pub const fn surface(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// A panel raised on it, hover and a selected item: an inner panel, a chip.
    pub const fn raised(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Its dividers and borders.
    pub const fn line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// Its text and headings, and its accent: a primary button on it takes this colour, with
    /// the surface's as its text.
    pub const fn text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// Its secondary text and hints.
    pub const fn muted(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// Whether every part is the other palette's.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Button colour roles, given to [`Roles::buttons`]. Each colour is given for light mode, then
/// dark mode.
///
/// ```
/// use navree_ui::theme::{ButtonRoles, Rgb};
///
/// let buttons = ButtonRoles::new()
///     .fill(Rgb::hex(0xf3f4f6), Rgb::hex(0x1f2937))
///     .line(Rgb::hex(0xd1d5db), Rgb::hex(0x374151))
///     .text(Rgb::hex(0x111827), Rgb::hex(0xf9fafb));
/// assert!(!buttons.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ButtonRoles([Option<Pair>; BUTTONS_LEN]);

impl ButtonRoles {
    /// Every button colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; BUTTONS_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// Secondary button fill (`--button`). Without it: `ink-3`.
    pub const fn fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// Secondary button border (`--button-line`). Without it: `transparent`.
    pub const fn line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Secondary button text (`--button-fg`). Without it: `fg`.
    pub const fn text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// Secondary button fill on hover (`--button-hover`). Without it: the button fill mixed 85%
    /// toward `fg`.
    pub const fn hover_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// Secondary button border on hover (`--button-hover-line`). Without it: the rest line.
    pub const fn hover_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// Secondary button fill while pressed (`--button-active`). Without it: the hover fill.
    pub const fn active_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// Secondary button border while pressed (`--button-active-line`). Without it: the hover line.
    pub const fn active_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// Secondary button text while pressed (`--button-active-fg`). Without it: `button-fg`.
    pub const fn active_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(7, light, dark)
    }

    /// Primary button fill on hover (`--primary-hover`). Without it: `accent` mixed 86% toward
    /// `hover-mix`.
    pub const fn primary_hover(self, light: Rgb, dark: Rgb) -> Self {
        self.with(8, light, dark)
    }

    /// Primary button fill while pressed (`--primary-active`). Without it: the primary hover fill.
    pub const fn primary_active(self, light: Rgb, dark: Rgb) -> Self {
        self.with(9, light, dark)
    }

    /// Outline button border (`--outline-line`). Without it: `line-2`.
    pub const fn outline_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(10, light, dark)
    }

    /// Outline button fill (`--outline`). Without it: `transparent`.
    pub const fn outline_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(11, light, dark)
    }

    /// Outline button text (`--outline-fg`). Without it: `fg`.
    pub const fn outline_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(12, light, dark)
    }

    /// Outline button fill on hover (`--outline-hover`). Without it: `ink-2`.
    pub const fn outline_hover_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(13, light, dark)
    }

    /// Destructive button fill (`--destructive`). Without it: a 10% tint of `danger`.
    pub const fn destructive_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(14, light, dark)
    }

    /// Destructive button text (`--destructive-fg`). Without it: `danger`.
    pub const fn destructive_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(15, light, dark)
    }

    /// Destructive button fill on hover (`--destructive-hover`). Without it: an 18% tint of
    /// `danger`.
    pub const fn destructive_hover_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(16, light, dark)
    }

    /// Whether no button colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Field colour roles, given to [`Roles::fields`]. Each colour is given for light mode, then
/// dark mode. When any disabled role is set, the stylesheet also writes
/// `--field-disabled-opacity:1` so disabled fields draw at full opacity in those colours.
///
/// ```
/// use navree_ui::theme::{FieldRoles, Rgb};
///
/// let fields = FieldRoles::new()
///     .placeholder(Rgb::hex(0x6b7280), Rgb::hex(0x9ca3af))
///     .invalid_line(Rgb::hex(0xdc2626), Rgb::hex(0xf87171));
/// assert!(!fields.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct FieldRoles([Option<Pair>; FIELDS_LEN]);

impl FieldRoles {
    /// Every field colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; FIELDS_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// Placeholder text in inputs and pickers (`--placeholder`). Without it: `fg-3`.
    pub const fn placeholder(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// The required-field mark (`--field-required`). Without it: `fg-3`.
    pub const fn required(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Field border on focus (`--field-focus-line`). Without it: `var(--focus-border,transparent)`.
    pub const fn focus_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// Focus halo colour (`--focus-halo`). Without it: a 25% tint of `ring`.
    pub const fn focus_halo(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// Invalid field border (`--invalid-line`). Without it: `danger`.
    pub const fn invalid_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// Invalid field focus ring or halo (`--invalid-ring`).
    pub const fn invalid_ring(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// Read-only field fill (`--field-readonly`). Without it: `ink-2`.
    pub const fn readonly_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// Disabled field fill (`--field-disabled`). Setting any disabled role also sets
    /// `--field-disabled-opacity:1`.
    pub const fn disabled_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(7, light, dark)
    }

    /// Disabled field border (`--field-disabled-line`).
    pub const fn disabled_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(8, light, dark)
    }

    /// Disabled field text (`--field-disabled-fg`), checked at 3:1.
    pub const fn disabled_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(9, light, dark)
    }

    /// Whether no field colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Table colour roles, given to [`Roles::tables`]. Each colour is given for light mode, then
/// dark mode.
///
/// ```
/// use navree_ui::theme::{Rgb, TableRoles};
///
/// let tables = TableRoles::new()
///     .head_fill(Rgb::hex(0xf3f4f6), Rgb::hex(0x111827))
///     .head_text(Rgb::hex(0x374151), Rgb::hex(0xd1d5db));
/// assert!(!tables.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct TableRoles([Option<Pair>; TABLES_LEN]);

impl TableRoles {
    /// Every table colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; TABLES_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// Table header background (`--table-head`). Without it: none on `Table`, `ink-1` on
    /// `DataTable`.
    pub const fn head_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// Table header text (`--table-head-fg`). Without it: `fg-2` on `Table`, `fg` on
    /// `DataTable`.
    pub const fn head_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Whether no table colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Application shell colour roles, given to [`Roles::shell`]. Each colour is given for light
/// mode, then dark mode.
///
/// ```
/// use navree_ui::theme::{Rgb, ShellRoles};
///
/// let shell = ShellRoles::new()
///     .sidebar_line(Rgb::hex(0xe5e7eb), Rgb::hex(0x1f2937))
///     .current_fill(Rgb::hex(0xe0e7ff), Rgb::hex(0x1e1b4b));
/// assert!(!shell.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ShellRoles([Option<Pair>; SHELL_LEN]);

impl ShellRoles {
    /// Every shell colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; SHELL_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// Sidebar divider border (`--sidebar-line`). Without it: `line`.
    pub const fn sidebar_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// Sidebar navigation group label text (`--nav-label`). Without it: `shell-muted`, then
    /// `fg-3`.
    pub const fn group_label(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Rule after a sidebar navigation group label (`--nav-rule`), drawn by ruled group-label
    /// looks. Without it: `line-2`.
    pub const fn group_rule(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// Current sidebar link background (`--nav-current`). Without it: `ink-3`.
    pub const fn current_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// Sidebar link count chip background (`--nav-count`), drawn by the chip look. Without it:
    /// `ink-3`.
    pub const fn count_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// Sidebar link count text (`--nav-count-fg`). Without it: `shell-muted`, then `fg-3`.
    pub const fn count_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// Record header card border (`--record-line`). Without it: `line`.
    pub const fn record_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// Whether no shell colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Toast, empty-state and alert colour roles, given to [`Roles::feedback`]. Each colour is given
/// for light mode, then dark mode.
///
/// ```
/// use navree_ui::theme::{FeedbackRoles, Rgb};
///
/// let feedback = FeedbackRoles::new()
///     .toast_fill(Rgb::hex(0xffffff), Rgb::hex(0x111827))
///     .empty_media_fill(Rgb::hex(0xf3f4f6), Rgb::hex(0x1f2937));
/// assert!(!feedback.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct FeedbackRoles([Option<Pair>; FEEDBACK_LEN]);

impl FeedbackRoles {
    /// Every feedback colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; FEEDBACK_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// Toast surface background (`--toast`). Without it: `ink-2`.
    pub const fn toast_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// Empty and state media container background (`--empty-media`). Without it: `ink-2`.
    pub const fn empty_media_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Empty and state media icon colour (`--empty-media-fg`), checked at 3:1. Without it: `fg`.
    pub const fn empty_media_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// Empty and state media container border (`--empty-media-line`). Without it: none.
    pub const fn empty_media_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// An alert's background (`--alert`). Without it: `ink-1`.
    pub const fn alert_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// An alert's border (`--alert-line`); a warning, danger or info alert keeps its tone's.
    /// Without it: `line-2`.
    pub const fn alert_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// An alert's title (`--alert-title-fg`), checked at 4.5:1 on the alert's background.
    /// Without it: `fg`.
    pub const fn alert_title_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// Whether no feedback colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Filter chip colour roles, given to [`Roles::chips`]. Each colour is given for light mode,
/// then dark mode.
///
/// ```
/// use navree_ui::theme::{ChipRoles, Rgb};
///
/// let chips = ChipRoles::new()
///     .fill(Rgb::hex(0xffffff), Rgb::hex(0x111827))
///     .text(Rgb::hex(0x111827), Rgb::hex(0xf9fafb));
/// assert!(!chips.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ChipRoles([Option<Pair>; CHIPS_LEN]);

impl ChipRoles {
    /// Every chip colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; CHIPS_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// Chip background (`--chip`). Without it: `card`, then `ink-1`.
    pub const fn fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// Chip border (`--chip-line`). Without it: `line-2`.
    pub const fn line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Chip label text (`--chip-fg`). Without it: `fg`.
    pub const fn text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// Chip count text (`--chip-count`). Without it: `fg-2`.
    pub const fn count(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// Selected chip background (`--chip-current`). Without it: `ink-3`.
    pub const fn current_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// Selected chip border (`--chip-current-line`). Without it: `line-3`.
    pub const fn current_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// Selected chip count text (`--chip-current-count`). Without it: `link`, then `fg`.
    pub const fn current_count(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// The check before a selected chip's label, from [`FilterChip::check`](crate::FilterChip::check)
    /// (`--chip-check`), checked at 3:1. Without it: the selected count's colour.
    pub const fn check(self, light: Rgb, dark: Rgb) -> Self {
        self.with(7, light, dark)
    }

    /// Selected chip label text (`--chip-current-fg`), checked at 4.5:1 on the selected chip's
    /// background. Without it: the chip label's colour.
    pub const fn current_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(8, light, dark)
    }

    /// Whether no chip colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// A record page's colour roles, given to [`Roles::record`]: the ring of its photo, the mark of
/// what is done, the strip of its steps, its facts, its pips, the line around a callout and the
/// figure inside a radial. Each colour is given for light mode, then dark mode.
///
/// ```
/// use navree_ui::theme::{RecordRoles, Rgb};
///
/// let record = RecordRoles::new()
///     .avatar_ring(Rgb::hex(0xf26b1d), Rgb::hex(0xff8a3d))
///     .success_mark(Rgb::hex(0x18ba92), Rgb::hex(0x2dd4a7));
/// assert!(!record.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct RecordRoles([Option<Pair>; RECORD_LEN]);

impl RecordRoles {
    /// Every record page colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; RECORD_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// The ring around a record's photo and its badge (`--avatar-ring`). Without it: `accent`.
    pub const fn avatar_ring(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// What is done: a done step's mark and the line after it, the ring of the current step, the
    /// online dot, a fact's copy button once it has copied, and a success radial
    /// (`--success-mark`). Without it: `success`.
    pub const fn success_mark(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// The ground of the strip of steps at the foot of a record header (`--record-steps`).
    /// Without it: `ink-2`.
    pub const fn steps_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// The text of a record header's facts (`--record-meta`). Without it: `fg-2`.
    pub const fn fact_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// The icons of a record header's facts, of a copy button and of a hidden value
    /// (`--record-meta-icon`). Without it: the facts' text colour.
    pub const fn fact_icon(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// A lit pip (`--pip-lit`). Without it: the orange tone's dot, then a mix of `amber` and
    /// `danger`.
    pub const fn pip_lit(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// A pip that is not lit (`--pip-empty`). Without it: `fg-3`.
    pub const fn pip_empty(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// The line around a callout, whatever its tone (`--callout-line`). Without it: the tint of
    /// the callout's tone that its ground is mixed from.
    pub const fn callout_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(7, light, dark)
    }

    /// The figure inside a radial (`--radial-fg`), checked at 4.5:1 on a card. Without it: `fg`.
    pub const fn radial_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(8, light, dark)
    }

    /// Whether no record page colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// The colour roles of tabs and their counts, given to [`Roles::tabs`]. Each colour is given for
/// light mode, then dark mode.
///
/// ```
/// use navree_ui::theme::{Rgb, TabRoles};
///
/// let tabs = TabRoles::new()
///     .current_line(Rgb::hex(0xf26b1d), Rgb::hex(0xff8a3d))
///     .current_count_fill(Rgb::hex(0x1f1d24), Rgb::hex(0xf4f4f5))
///     .current_count_text(Rgb::hex(0xffffff), Rgb::hex(0x1f1d24));
/// assert!(!tabs.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct TabRoles([Option<Pair>; TABS_LEN]);

impl TabRoles {
    /// Every tab colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; TABS_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// A tab's text at rest (`--tab-fg`). Without it: `fg-2`.
    pub const fn text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// A hovered tab's text (`--tab-hover-fg`). Without it: `fg`.
    pub const fn hover_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// The open tab's text (`--tab-current-fg`). Without it: `fg`.
    pub const fn current_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// The line under the open tab of underlined tabs (`--tab-line`). Without it: `fg`.
    pub const fn current_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// The line under a hovered tab of underlined tabs (`--tab-hover-line`). Without it:
    /// `line-3`.
    pub const fn hover_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// A tab's count (`--tab-count`). Without it: `ink-3`.
    pub const fn count_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// The text of a tab's count (`--tab-count-fg`). Without it: `fg-2`.
    pub const fn count_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// The open tab's count (`--tab-current-count`). Without it: the other counts' fill.
    pub const fn current_count_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(7, light, dark)
    }

    /// The text of the open tab's count (`--tab-current-count-fg`). Without it: the other counts'
    /// text.
    pub const fn current_count_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(8, light, dark)
    }

    /// Whether no tab colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// An activity stream's colour roles, given to [`Roles::activity`]: its
/// [`ActivityCard`](crate::ActivityCard)s, a recording, file rows and the labelled lines. Each
/// colour is given for light mode, then dark mode, and each text is checked against what it
/// is drawn on.
///
/// ```
/// use navree_ui::theme::{ActivityRoles, Rgb};
///
/// let activity = ActivityRoles::new()
///     .card_fill(Rgb::hex(0xffffff), Rgb::hex(0x111827))
///     .actor(Rgb::hex(0x111827), Rgb::hex(0xf9fafb));
/// assert!(!activity.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ActivityRoles([Option<Pair>; ACTIVITY_LEN]);

impl ActivityRoles {
    /// Every activity colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; ACTIVITY_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// A card's background (`--activity-card`). Without it: `card`, then `ink-1`.
    pub const fn card_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// A card's border, and the line between file rows (`--activity-card-line`). Without it:
    /// `line`.
    pub const fn card_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// Who did it and a card's title (`--activity-actor`). Without it: `fg`.
    pub const fn actor(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// A card's text, a quote and the strong part of a fact (`--activity-text`). Without it:
    /// `fg-1`.
    pub const fn text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// A card's facts, its pin, a call's details, a system row and a file's size
    /// (`--activity-meta`). Without it: `fg-2`.
    pub const fn meta(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// The time, a quote's note, a recording's time and the quiet icons
    /// (`--activity-time`). Without it: `fg-3`.
    pub const fn time(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// The tinted block of a quote and a recording (`--activity-inset`). Without it: `ink-2`.
    pub const fn inset_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// A recording's track (`--activity-track`). Without it: `line-2`.
    pub const fn track(self, light: Rgb, dark: Rgb) -> Self {
        self.with(7, light, dark)
    }

    /// The played part of a recording's track (`--activity-track-fill`), checked at 3:1 on
    /// the track. Without it: `accent`.
    pub const fn track_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(8, light, dark)
    }

    /// The border around file rows (`--activity-files-line`). Without it: `line-2`.
    pub const fn files_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(9, light, dark)
    }

    /// A file row under the pointer (`--activity-file-hover`). Without it: `ink-2`.
    pub const fn file_hover(self, light: Rgb, dark: Rgb) -> Self {
        self.with(10, light, dark)
    }

    /// A recording's play button (`--activity-play`). Without it: the accent at 14%.
    pub const fn play_fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(11, light, dark)
    }

    /// A recording's play icon (`--activity-play-fg`), checked at 3:1 on its button. Without
    /// it: `accent-text`.
    pub const fn play_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(12, light, dark)
    }

    /// A labelled line's line (`--divider-line`). Without it: `line`.
    pub const fn divider_line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(13, light, dark)
    }

    /// A labelled line's label (`--divider-fg`), checked on the page. Without it: `fg-2`.
    pub const fn divider_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(14, light, dark)
    }

    /// Whether no activity colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// A [`Composer`](crate::Composer)'s colour roles, given to [`Roles::composer`]. Each colour
/// is given for light mode, then dark mode.
///
/// ```
/// use navree_ui::theme::{ComposerRoles, Rgb};
///
/// let composer = ComposerRoles::new()
///     .fill(Rgb::hex(0xffffff), Rgb::hex(0x111827))
///     .current_mark(Rgb::hex(0x0b5cad), Rgb::hex(0x93c5fd));
/// assert!(!composer.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ComposerRoles([Option<Pair>; COMPOSER_LEN]);

impl ComposerRoles {
    /// Every composer colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; COMPOSER_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// The frame's background (`--composer`). Without it: `card`, then `ink-1`.
    pub const fn fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// The frame's border and the line under the kinds (`--composer-line`). Without it:
    /// `line`.
    pub const fn line(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// A kind's label (`--composer-kind-fg`). Without it: `fg-1`.
    pub const fn kind_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// A kind's icon (`--composer-kind-icon`), checked at 3:1. Without it: `fg-3`.
    pub const fn kind_icon(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// The current kind's underline and icon (`--composer-kind-current`), checked at 3:1.
    /// Without it: `accent`.
    pub const fn current_mark(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// The current kind's label (`--composer-kind-current-fg`). Without it: `fg`.
    pub const fn current_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// A locked kind's label and icons (`--composer-kind-locked-fg`): it can't be used, so
    /// it is not held to a contrast. Without it: `fg-3`.
    pub const fn locked_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// Whether no composer colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// The colour roles of [`Text`](crate::Text)'s own looks, given to [`Roles::text`]. Each colour
/// is given for light mode, then dark mode.
///
/// ```
/// use navree_ui::theme::{Rgb, TextRoles};
///
/// let text = TextRoles::new().strong(Rgb::hex(0x0f0d15), Rgb::hex(0xf4f4f5));
/// assert!(!text.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct TextRoles([Option<Pair>; TEXT_LEN]);

impl TextRoles {
    /// Every text colour at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; TEXT_LEN])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// Strong text, from [`Text::strong`](crate::Text::strong) (`--strong-fg`), checked at 4.5:1
    /// on the page and on a card. A muted or toned text keeps its own colour. Without it: the
    /// colour of the text around it.
    pub const fn strong(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// Whether no text colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Colours for things one token paints today, each in both palettes and each falling back
/// to today's value: white cards beside an off-white sidebar, a ghost button in the text's own
/// colour, grouped part roles, tones and the inverse surface. A theme takes them with
/// [`Theme::with_roles`](super::Theme::with_roles), which refuses any whose contrast falls
/// short in light or in dark. Each colour is given for a page in light mode, then in dark mode.
///
/// ```
/// use navree_ui::theme::{Inverse, Rgb, Roles, Theme, ThemeId};
///
/// let roles = Roles::new()
///     .card(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
///     .field(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
///     .inverse(
///         Inverse::new()
///             .surface(Rgb::hex(0x0a0a0a), Rgb::hex(0xeaeae7))
///             .text(Rgb::hex(0xffffff), Rgb::hex(0x0a0a0a)),
///     );
/// let theme = Theme::NAVREE
///     .renamed(ThemeId::parse("agra").unwrap(), "Agra")
///     .with_roles(roles)
///     .unwrap();
/// assert!(theme.css().unwrap().contains("--card:light-dark(#ffffff,#0f1411)"));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[must_use]
pub struct Roles {
    plain: [Option<Pair>; ROLES],
    parts: [Option<Pair>; PART_ROLES],
    tones: Tones,
}

// An array longer than 32 has no `Default` of its own.
impl Default for Roles {
    fn default() -> Self {
        Self::new()
    }
}

impl Roles {
    /// The longest `-r` short-form segment: `-r` plus 17 roles × 13 bytes.
    pub(crate) const PLAIN_FORM_MOST: usize = 2 + ROLES * 13;

    /// The longest `-p` short-form segment: `-p` plus each part role's 14 bytes.
    pub(crate) const PARTS_FORM_MOST: usize = 2 + PART_ROLES * 14;

    /// No role or tone set: every thing in its token's colour.
    pub const fn new() -> Self {
        Self {
            plain: [None; ROLES],
            parts: [None; PART_ROLES],
            tones: Tones::new(),
        }
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.plain[at] = Some((light, dark));
        self
    }

    const fn put_parts<const N: usize>(mut self, from: usize, group: [Option<Pair>; N]) -> Self {
        let mut at = 0;
        while at < N {
            self.parts[from + at] = group[at];
            at += 1;
        }
        self
    }

    /// Cards, stats, fact cards, tables, dialogs, sheets, popovers and menus: the surfaces
    /// above the page. Without it, `ink-1`, which the sidebar and a table's header keep.
    pub const fn card(self, light: Rgb, dark: Rgb) -> Self {
        self.with(CARD, light, dark)
    }

    /// Inputs, text areas, selects, input groups, checkboxes and radios, the select and
    /// combobox controls and the phone input. Without it, `ink-1`.
    pub const fn field(self, light: Rgb, dark: Rgb) -> Self {
        self.with(FIELD, light, dark)
    }

    /// The text of a ghost button, such as the icon buttons of a top bar. Without it, `fg-2`.
    pub const fn ghost_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// The sidebar's quieter text: the brand's context line, the user's email, the groups'
    /// labels and the counts. Without it, `fg-3`.
    pub const fn shell_muted(self, light: Rgb, dark: Rgb) -> Self {
        self.with(SHELL_MUTED, light, dark)
    }

    /// The track of segmented tabs and of a segmented button group. Without it, `ink-2`.
    pub const fn segment_track(self, light: Rgb, dark: Rgb) -> Self {
        self.with(4, light, dark)
    }

    /// The chosen tab, or the current link, on a segmented track. Without it, `ink-3`.
    pub const fn segment_on(self, light: Rgb, dark: Rgb) -> Self {
        self.with(5, light, dark)
    }

    /// A selected row of a table. Without it, `ink-3`.
    pub const fn selected_row(self, light: Rgb, dark: Rgb) -> Self {
        self.with(6, light, dark)
    }

    /// The text of a sidebar link at rest. Without it, `fg-2`.
    pub const fn nav_text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(NAV_FG, light, dark)
    }

    /// The text of the sidebar's current link. Without it, `fg`.
    pub const fn nav_text_current(self, light: Rgb, dark: Rgb) -> Self {
        self.with(NAV_FG_CURRENT, light, dark)
    }

    /// The `/` between the crumbs of a breadcrumb. Without it, `fg-3`. It is a mark with no
    /// meaning of its own, so it may be as faint as a rule, and the theme builder checks no
    /// contrast for it.
    pub const fn breadcrumb_separator(self, light: Rgb, dark: Rgb) -> Self {
        self.with(9, light, dark)
    }

    /// Link text: the link button's text, a hovered table link, a link-style toast action and a
    /// selected filter chip's count (`--link`). Without it, `fg`.
    pub const fn link(self, light: Rgb, dark: Rgb) -> Self {
        self.with(LINK, light, dark)
    }

    /// The icon of a sidebar link at rest and on hover (`--nav-icon`), checked at 3:1 against
    /// the sidebar surface and its hover. Without it, the link's own colour (`nav-fg`, then
    /// `fg-2` at rest, and `fg` on hover).
    ///
    /// ```
    /// use navree_ui::theme::{Rgb, Roles, Theme, ThemeId};
    ///
    /// let theme = Theme::NAVREE
    ///     .renamed(ThemeId::parse("kesar").unwrap(), "Kesar")
    ///     .with_roles(Roles::new().nav_icon(Rgb::hex(0x0b5cad), Rgb::hex(0x93c5fd)))
    ///     .unwrap();
    /// assert!(theme.css().unwrap().contains("--nav-icon:light-dark(#0b5cad,#93c5fd)"));
    /// ```
    pub const fn nav_icon(self, light: Rgb, dark: Rgb) -> Self {
        self.with(NAV_ICON, light, dark)
    }

    /// The inverse surface's colours, in place of any set before.
    pub const fn inverse(mut self, inverse: Inverse) -> Self {
        let mut at = 0;
        while at < ROLES - INVERSE {
            self.plain[INVERSE + at] = inverse.0[at];
            at += 1;
        }
        self
    }

    /// Button colour roles, in place of any set before.
    pub const fn buttons(self, buttons: ButtonRoles) -> Self {
        self.put_parts(BUTTONS_AT, buttons.0)
    }

    /// Field colour roles, in place of any set before.
    pub const fn fields(self, fields: FieldRoles) -> Self {
        self.put_parts(FIELDS_AT, fields.0)
    }

    /// Table colour roles, in place of any set before.
    pub const fn tables(self, tables: TableRoles) -> Self {
        self.put_parts(TABLES_AT, tables.0)
    }

    /// Application shell colour roles, in place of any set before.
    pub const fn shell(self, shell: ShellRoles) -> Self {
        self.put_parts(SHELL_AT, shell.0)
    }

    /// Toast and empty-state colour roles, in place of any set before.
    pub const fn feedback(self, feedback: FeedbackRoles) -> Self {
        self.put_parts(FEEDBACK_AT, feedback.0)
    }

    /// Filter chip colour roles, in place of any set before.
    pub const fn chips(self, chips: ChipRoles) -> Self {
        self.put_parts(CHIPS_AT, chips.0)
    }

    /// A record page's colour roles, in place of any set before.
    pub const fn record(self, record: RecordRoles) -> Self {
        self.put_parts(RECORD_AT, record.0)
    }

    /// Tab colour roles, in place of any set before.
    pub const fn tabs(self, tabs: TabRoles) -> Self {
        self.put_parts(TABS_AT, tabs.0)
    }

    /// An activity stream's colour roles, in place of any set before.
    pub const fn activity(self, activity: ActivityRoles) -> Self {
        self.put_parts(ACTIVITY_AT, activity.0)
    }

    /// A composer's colour roles, in place of any set before.
    pub const fn composer(self, composer: ComposerRoles) -> Self {
        self.put_parts(COMPOSER_AT, composer.0)
    }

    /// Text's own colour roles, in place of any set before.
    pub const fn text(self, text: TextRoles) -> Self {
        self.put_parts(TEXT_AT, text.0)
    }

    /// Status and category tone colours and mappings, in place of any set before.
    pub const fn tones(mut self, tones: Tones) -> Self {
        self.tones = tones;
        self
    }

    /// Whether no role or tone is set.
    pub fn is_default(&self) -> bool {
        self.plain.iter().all(Option::is_none)
            && self.parts.iter().all(Option::is_none)
            && self.tones.is_empty()
    }

    /// Every `-r` role set, with its colours, in [`TABLE`]'s order.
    fn values(&self) -> impl Iterator<Item = (usize, &'static Role, Pair)> + '_ {
        TABLE
            .iter()
            .enumerate()
            .filter_map(|(at, role)| self.plain[at].map(|pair| (at, role, pair)))
    }

    /// Every `-p` part role set, with its colours, in [`PART_TABLE`]'s order.
    fn part_values(&self) -> impl Iterator<Item = (usize, &'static PartRole, Pair)> + '_ {
        PART_TABLE
            .iter()
            .enumerate()
            .filter_map(|(at, role)| self.parts[at].map(|pair| (at, role, pair)))
    }

    /// The plain `-r` roles' colours in one palette.
    fn plain(&self, side: Side) -> [Option<Rgb>; INVERSE] {
        let mut out = [None; INVERSE];
        for (at, colour) in out.iter_mut().enumerate() {
            *colour = self.plain[at].map(|pair| pick(pair, side));
        }
        out
    }

    /// Whether any part of the inverse surface is set.
    fn has_inverse(&self) -> bool {
        self.plain[INVERSE..].iter().any(Option::is_some)
    }

    /// Whether any disabled-field role is set.
    fn has_disabled_field(&self) -> bool {
        self.parts[FIELD_DISABLED].is_some()
            || self.parts[FIELD_DISABLED_LINE].is_some()
            || self.parts[FIELD_DISABLED_FG].is_some()
    }

    /// The palette and the plain roles inside the inverse surface, on a page in `side`'s
    /// mode: the other palette and its roles, with the inverse parts in place. A role the
    /// surface sets to its own token's colour there is left out: the token stands for it.
    fn inside(&self, spec: &ThemeSpec, side: Side) -> (Palette, [Option<Rgb>; INVERSE]) {
        let other = other(side);
        let mut palette = *spec.palette(other);
        let mut plain = self.plain(other);
        for at in INVERSE..ROLES {
            let Some(pair) = self.plain[at] else { continue };
            let colour = pick(pair, side);
            let (tokens, roles) = inverse_tokens(at);
            for token in tokens {
                palette.set(*token, colour);
            }
            for role in roles {
                plain[*role] = Some(colour);
            }
        }
        for (at, colour) in plain.iter_mut().enumerate() {
            if *colour == Some(palette.get(TABLE[at].stands_for)) {
                *colour = None;
            }
        }
        (palette, plain)
    }

    /// The inverse part that sets `token` inside the surface, if one does.
    fn part_of(&self, token: Token) -> Option<&'static str> {
        (INVERSE..ROLES)
            .find(|at| self.plain[*at].is_some() && inverse_tokens(*at).0.contains(&token))
            .map(|at| TABLE[at].name)
    }

    /// The pairs that fall short, each by the role it draws, with what and why: empty
    /// when every role and tone reads in both palettes.
    pub(crate) fn errors(&self, spec: &ThemeSpec) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        if self.is_default() {
            return out;
        }
        for side in Side::BOTH {
            let palette = spec.palette(side);
            check(palette, &self.plain(side), side, None, &mut out);
            if self.has_inverse() {
                let (inv_palette, inv_plain) = self.inside(spec, side);
                check(&inv_palette, &inv_plain, side, Some(self), &mut out);
            }
            self.check_declared(palette, side, &mut out);
        }
        self.tones.errors(spec, self.plain[CARD], &mut out);
        out
    }

    /// Measures every declared-pair role (`nav-fg`, `nav-fg-current`, `nav-icon`, `link` and
    /// the part roles) only in the pairs it is drawn in, for one palette.
    fn check_declared(&self, palette: &Palette, side: Side, out: &mut Vec<(String, String)>) {
        let plain = |at: usize| self.plain[at].map(|pair| pick(pair, side));
        let part = |at: usize| self.parts[at].map(|pair| pick(pair, side));

        let page = (palette.get(Token::Ink0), "ink-0");
        let sidebar = (palette.get(Token::Ink1), "ink-1");
        let card = match plain(CARD) {
            Some(c) => (c, "card"),
            None => (palette.get(Token::Ink1), "ink-1"),
        };
        let field = match plain(FIELD) {
            Some(c) => (c, "field"),
            None => (palette.get(Token::Ink1), "ink-1"),
        };
        let fg = (palette.get(Token::Fg), "fg");
        let fg2 = (palette.get(Token::Fg2), "fg-2");
        let fg3 = (palette.get(Token::Fg3), "fg-3");
        let ink2 = (palette.get(Token::Ink2), "ink-2");
        let ink3 = (palette.get(Token::Ink3), "ink-3");
        let accent = palette.get(Token::Accent);
        let accent_ink = (palette.get(Token::AccentInk), "accent-ink");
        let danger = (palette.get(Token::Danger), "danger");
        let shell_muted = match plain(SHELL_MUTED) {
            Some(c) => (c, "shell-muted"),
            None => fg3,
        };
        let link = match plain(LINK) {
            Some(c) => (c, "link"),
            None => fg,
        };

        // nav-fg: on sidebar surface (ink-1) and hover (ink-2).
        if let Some(nav_fg) = plain(NAV_FG) {
            check_declared_pair("nav-fg", (nav_fg, "nav-fg"), sidebar, 4.5, side, out);
            check_declared_pair("nav-fg", (nav_fg, "nav-fg"), ink2, 4.5, side, out);
        }

        // nav-icon: sidebar item icon on sidebar surface (ink-1) and hover (ink-2), 3:1.
        if let Some(nav_icon) = plain(NAV_ICON) {
            check_declared_pair("nav-icon", (nav_icon, "nav-icon"), sidebar, 3.0, side, out);
            check_declared_pair("nav-icon", (nav_icon, "nav-icon"), ink2, 3.0, side, out);
        }

        // nav-fg-current / nav-current: on the current item (nav-current or ink-3).
        if plain(NAV_FG_CURRENT).is_some() || part(NAV_CURRENT).is_some() {
            let text = match plain(NAV_FG_CURRENT) {
                Some(c) => (c, "nav-fg-current"),
                None => fg,
            };
            let bg = match part(NAV_CURRENT) {
                Some(c) => (c, "nav-current"),
                None => ink3,
            };
            let owner = if plain(NAV_FG_CURRENT).is_some() {
                "nav-fg-current"
            } else {
                "nav-current"
            };
            check_declared_pair(owner, text, bg, 4.5, side, out);
        }

        // link: text on page, card, sidebar.
        if let Some(link_c) = plain(LINK) {
            check_declared_pair("link", (link_c, "link"), page, 4.5, side, out);
            check_declared_pair("link", (link_c, "link"), card, 4.5, side, out);
            check_declared_pair("link", (link_c, "link"), sidebar, 4.5, side, out);
        }

        // Buttons: secondary rest, hover, active.
        let btn_base = match part(BTN_FILL) {
            Some(c) => (c, "button"),
            None => ink3,
        };
        let btn_fg = match part(BTN_FG) {
            Some(c) => (c, "button-fg"),
            None => fg,
        };
        if part(BTN_FILL).is_some() || part(BTN_FG).is_some() {
            let owner = if part(BTN_FG).is_some() {
                "button-fg"
            } else {
                "button"
            };
            check_declared_pair(owner, btn_fg, btn_base, 4.5, side, out);
        }
        let btn_hover_bg = match part(BTN_HOVER) {
            Some(c) => (c, "button-hover".to_owned()),
            None => (
                btn_base.0.mix(fg.0, 0.15),
                format!("{} 85% into fg", btn_base.1),
            ),
        };
        if part(BTN_FILL).is_some() || part(BTN_FG).is_some() || part(BTN_HOVER).is_some() {
            let owner = if part(BTN_FG).is_some() {
                "button-fg"
            } else if part(BTN_HOVER).is_some() {
                "button-hover"
            } else {
                "button"
            };
            check_declared_pair(
                owner,
                btn_fg,
                (btn_hover_bg.0, &btn_hover_bg.1),
                4.5,
                side,
                out,
            );
        }
        if part(BTN_ACTIVE).is_some() || part(BTN_ACTIVE_FG).is_some() {
            let active_fg = match part(BTN_ACTIVE_FG) {
                Some(c) => (c, "button-active-fg"),
                None => btn_fg,
            };
            let active_bg = match part(BTN_ACTIVE) {
                Some(c) => (c, "button-active"),
                None => (btn_hover_bg.0, btn_hover_bg.1.as_str()),
            };
            let owner = if part(BTN_ACTIVE_FG).is_some() {
                "button-active-fg"
            } else {
                "button-active"
            };
            check_declared_pair(owner, active_fg, active_bg, 4.5, side, out);
        }

        // Buttons: primary hover, primary active.
        if let Some(bg) = part(BTN_PRIMARY_HOVER) {
            check_declared_pair(
                "primary-hover",
                accent_ink,
                (bg, "primary-hover"),
                4.5,
                side,
                out,
            );
        }
        if let Some(bg) = part(BTN_PRIMARY_ACTIVE) {
            check_declared_pair(
                "primary-active",
                accent_ink,
                (bg, "primary-active"),
                4.5,
                side,
                out,
            );
        }
        let _ = accent;

        // Buttons: outline rest & hover.
        let outline_fg = match part(BTN_OUTLINE_FG) {
            Some(c) => (c, "outline-fg"),
            None => fg,
        };
        if let Some(bg) = part(BTN_OUTLINE_FILL) {
            let owner = if part(BTN_OUTLINE_FG).is_some() {
                "outline-fg"
            } else {
                "outline"
            };
            check_declared_pair(owner, outline_fg, (bg, "outline"), 4.5, side, out);
        } else if let Some(text) = part(BTN_OUTLINE_FG) {
            check_declared_pair("outline-fg", (text, "outline-fg"), page, 4.5, side, out);
            check_declared_pair("outline-fg", (text, "outline-fg"), card, 4.5, side, out);
        }
        if part(BTN_OUTLINE_FG).is_some() || part(BTN_OUTLINE_HOVER).is_some() {
            let bg = match part(BTN_OUTLINE_HOVER) {
                Some(c) => (c, "outline-hover"),
                None => ink2,
            };
            let owner = if part(BTN_OUTLINE_FG).is_some() {
                "outline-fg"
            } else {
                "outline-hover"
            };
            check_declared_pair(owner, outline_fg, bg, 4.5, side, out);
        }

        // Buttons: destructive rest & hover.
        let destructive_fg = match part(BTN_DESTRUCTIVE_FG) {
            Some(c) => (c, "destructive-fg"),
            None => danger,
        };
        if let Some(bg) = part(BTN_DESTRUCTIVE_FILL) {
            let owner = if part(BTN_DESTRUCTIVE_FG).is_some() {
                "destructive-fg"
            } else {
                "destructive"
            };
            check_declared_pair(owner, destructive_fg, (bg, "destructive"), 4.5, side, out);
        } else if let Some(text) = part(BTN_DESTRUCTIVE_FG) {
            let over_page = danger.0.over(page.0, 0.10);
            let over_card = danger.0.over(card.0, 0.10);
            let card_tint = format!("danger 10% over {}", card.1);
            check_declared_pair(
                "destructive-fg",
                (text, "destructive-fg"),
                (over_page, "danger 10% over ink-0"),
                4.5,
                side,
                out,
            );
            check_declared_pair(
                "destructive-fg",
                (text, "destructive-fg"),
                (over_card, &card_tint),
                4.5,
                side,
                out,
            );
        }
        if let Some(bg) = part(BTN_DESTRUCTIVE_HOVER) {
            let owner = if part(BTN_DESTRUCTIVE_FG).is_some() {
                "destructive-fg"
            } else {
                "destructive-hover"
            };
            check_declared_pair(
                owner,
                destructive_fg,
                (bg, "destructive-hover"),
                4.5,
                side,
                out,
            );
        } else if let Some(text) = part(BTN_DESTRUCTIVE_FG) {
            let over_page = danger.0.over(page.0, 0.18);
            let over_card = danger.0.over(card.0, 0.18);
            let card_tint = format!("danger 18% over {}", card.1);
            check_declared_pair(
                "destructive-fg",
                (text, "destructive-fg"),
                (over_page, "danger 18% over ink-0"),
                4.5,
                side,
                out,
            );
            check_declared_pair(
                "destructive-fg",
                (text, "destructive-fg"),
                (over_card, &card_tint),
                4.5,
                side,
                out,
            );
        }

        // Fields: placeholder, required, invalid-line (3:1), readonly, disabled (3:1).
        if let Some(c) = part(FIELD_PLACEHOLDER) {
            check_declared_pair("placeholder", (c, "placeholder"), field, 4.5, side, out);
        }
        if let Some(c) = part(FIELD_REQUIRED) {
            check_declared_pair(
                "field-required",
                (c, "field-required"),
                page,
                4.5,
                side,
                out,
            );
            check_declared_pair(
                "field-required",
                (c, "field-required"),
                card,
                4.5,
                side,
                out,
            );
        }
        if let Some(c) = part(FIELD_INVALID_LINE) {
            check_declared_pair("invalid-line", (c, "invalid-line"), field, 3.0, side, out);
        }
        if let Some(bg) = part(FIELD_READONLY) {
            check_declared_pair("field-readonly", fg, (bg, "field-readonly"), 4.5, side, out);
        }
        if part(FIELD_DISABLED).is_some() || part(FIELD_DISABLED_FG).is_some() {
            let text = match part(FIELD_DISABLED_FG) {
                Some(c) => (c, "field-disabled-fg"),
                None => fg,
            };
            let bg = match part(FIELD_DISABLED) {
                Some(c) => (c, "field-disabled"),
                None => field,
            };
            let owner = if part(FIELD_DISABLED_FG).is_some() {
                "field-disabled-fg"
            } else {
                "field-disabled"
            };
            check_declared_pair(owner, text, bg, 3.0, side, out);
        }

        // Tables: head-fill, head-text.
        match (part(TABLE_HEAD), part(TABLE_HEAD_FG)) {
            (Some(bg), Some(text)) => {
                check_declared_pair(
                    "table-head-fg",
                    (text, "table-head-fg"),
                    (bg, "table-head"),
                    4.5,
                    side,
                    out,
                );
            }
            (Some(bg), None) => {
                check_declared_pair("table-head", fg2, (bg, "table-head"), 4.5, side, out);
                check_declared_pair("table-head", fg, (bg, "table-head"), 4.5, side, out);
            }
            (None, Some(text)) => {
                check_declared_pair(
                    "table-head-fg",
                    (text, "table-head-fg"),
                    sidebar,
                    4.5,
                    side,
                    out,
                );
                check_declared_pair(
                    "table-head-fg",
                    (text, "table-head-fg"),
                    card,
                    4.5,
                    side,
                    out,
                );
            }
            (None, None) => {}
        }

        // Shell: group-label, count-fill, count-text.
        if let Some(c) = part(NAV_LABEL) {
            check_declared_pair("nav-label", (c, "nav-label"), sidebar, 4.5, side, out);
        }
        if part(NAV_COUNT).is_some() || part(NAV_COUNT_FG).is_some() {
            let text = match part(NAV_COUNT_FG) {
                Some(c) => (c, "nav-count-fg"),
                None => shell_muted,
            };
            let bg = match part(NAV_COUNT) {
                Some(c) => (c, "nav-count"),
                None => sidebar,
            };
            let owner = if part(NAV_COUNT_FG).is_some() {
                "nav-count-fg"
            } else {
                "nav-count"
            };
            check_declared_pair(owner, text, bg, 4.5, side, out);
        }

        // Feedback: toast, empty-media (3:1).
        if let Some(bg) = part(TOAST) {
            check_declared_pair("toast", fg, (bg, "toast"), 4.5, side, out);
            check_declared_pair("toast", fg2, (bg, "toast"), 4.5, side, out);
            if plain(LINK).is_some() {
                check_declared_pair("toast", link, (bg, "toast"), 4.5, side, out);
            }
        }
        if part(EMPTY_MEDIA).is_some() || part(EMPTY_MEDIA_FG).is_some() {
            let text = match part(EMPTY_MEDIA_FG) {
                Some(c) => (c, "empty-media-fg"),
                None => fg,
            };
            let bg = match part(EMPTY_MEDIA) {
                Some(c) => (c, "empty-media"),
                None => ink2,
            };
            let owner = if part(EMPTY_MEDIA_FG).is_some() {
                "empty-media-fg"
            } else {
                "empty-media"
            };
            check_declared_pair(owner, text, bg, 3.0, side, out);
        }

        // Alerts: the title on the alert's ground, and the words beside it once the ground is set.
        let alert_bg = match part(ALERT_FILL) {
            Some(c) => (c, "alert"),
            None => (palette.get(Token::Ink1), "ink-1"),
        };
        if part(ALERT_FILL).is_some() || part(ALERT_TITLE_FG).is_some() {
            let (title, owner) = match part(ALERT_TITLE_FG) {
                Some(c) => ((c, "alert-title-fg"), "alert-title-fg"),
                None => (fg, "alert"),
            };
            check_declared_pair(owner, title, alert_bg, 4.5, side, out);
        }
        if part(ALERT_FILL).is_some() {
            let fg1 = (palette.get(Token::Fg1), "fg-1");
            check_declared_pair("alert", fg1, alert_bg, 4.5, side, out);
            check_declared_pair("alert", fg2, alert_bg, 4.5, side, out);
        }

        // Chips: fill, text, count, current-fill, current-text, current-count.
        let chip_bg = match part(CHIP_FILL) {
            Some(c) => (c, "chip"),
            None => card,
        };
        let chip_fg = match part(CHIP_FG) {
            Some(c) => (c, "chip-fg"),
            None => fg,
        };
        let chip_current_bg = match part(CHIP_CURRENT) {
            Some(c) => (c, "chip-current"),
            None => ink3,
        };
        if part(CHIP_FILL).is_some() || part(CHIP_FG).is_some() {
            let owner = if part(CHIP_FG).is_some() {
                "chip-fg"
            } else {
                "chip"
            };
            check_declared_pair(owner, chip_fg, chip_bg, 4.5, side, out);
        }
        if part(CHIP_FILL).is_some() || part(CHIP_COUNT).is_some() {
            let count = match part(CHIP_COUNT) {
                Some(c) => (c, "chip-count"),
                None => fg2,
            };
            let owner = if part(CHIP_COUNT).is_some() {
                "chip-count"
            } else {
                "chip"
            };
            check_declared_pair(owner, count, chip_bg, 4.5, side, out);
        }
        if part(CHIP_CURRENT).is_some()
            || part(CHIP_FG).is_some()
            || part(CHIP_CURRENT_FG).is_some()
        {
            let (text, owner) = match part(CHIP_CURRENT_FG) {
                Some(c) => ((c, "chip-current-fg"), "chip-current-fg"),
                None if part(CHIP_FG).is_some() => (chip_fg, "chip-fg"),
                None => (chip_fg, "chip-current"),
            };
            check_declared_pair(owner, text, chip_current_bg, 4.5, side, out);
        }
        if part(CHIP_CURRENT).is_some() || part(CHIP_CURRENT_COUNT).is_some() {
            let count = match part(CHIP_CURRENT_COUNT) {
                Some(c) => (c, "chip-current-count"),
                None => link,
            };
            let owner = if part(CHIP_CURRENT_COUNT).is_some() {
                "chip-current-count"
            } else {
                "chip-current"
            };
            check_declared_pair(owner, count, chip_current_bg, 4.5, side, out);
        }
        if part(CHIP_CURRENT).is_some() || part(CHIP_CHECK).is_some() {
            let check = match part(CHIP_CHECK) {
                Some(c) => (c, "chip-check"),
                None => match part(CHIP_CURRENT_COUNT) {
                    Some(c) => (c, "chip-current-count"),
                    None => link,
                },
            };
            let owner = if part(CHIP_CHECK).is_some() {
                "chip-check"
            } else {
                "chip-current"
            };
            check_declared_pair(owner, check, chip_current_bg, 3.0, side, out);
        }

        // A record page: its facts' text on its card, and its steps' words on their strip. The
        // rest of its roles are marks beside words that say the same.
        if let Some(c) = part(RECORD_META) {
            check_declared_pair("record-meta", (c, "record-meta"), card, 4.5, side, out);
        }
        if let Some(bg) = part(RECORD_STEPS) {
            check_declared_pair("record-steps", fg2, (bg, "record-steps"), 4.5, side, out);
        }

        // Tabs: their text on the page and on a card, and each count's figures on its fill. A
        // count's figures are bold and stand beside the tab's name, so they need 3:1, as a
        // design's solid count of white on its brand colour draws them.
        for (at, name) in [
            (TAB_FG, "tab-fg"),
            (TAB_HOVER_FG, "tab-hover-fg"),
            (TAB_CURRENT_FG, "tab-current-fg"),
        ] {
            if let Some(c) = part(at) {
                check_declared_pair(name, (c, name), page, 4.5, side, out);
                check_declared_pair(name, (c, name), card, 4.5, side, out);
            }
        }
        let count_bg = match part(TAB_COUNT) {
            Some(c) => (c, "tab-count"),
            None => ink3,
        };
        let count_fg = match part(TAB_COUNT_FG) {
            Some(c) => (c, "tab-count-fg"),
            None => fg2,
        };
        if part(TAB_COUNT).is_some() || part(TAB_COUNT_FG).is_some() {
            let owner = if part(TAB_COUNT_FG).is_some() {
                "tab-count-fg"
            } else {
                "tab-count"
            };
            check_declared_pair(owner, count_fg, count_bg, 3.0, side, out);
        }
        if part(TAB_CURRENT_COUNT).is_some() || part(TAB_CURRENT_COUNT_FG).is_some() {
            let text = match part(TAB_CURRENT_COUNT_FG) {
                Some(c) => (c, "tab-current-count-fg"),
                None => count_fg,
            };
            let bg = match part(TAB_CURRENT_COUNT) {
                Some(c) => (c, "tab-current-count"),
                None => count_bg,
            };
            let owner = if part(TAB_CURRENT_COUNT_FG).is_some() {
                "tab-current-count-fg"
            } else {
                "tab-current-count"
            };
            check_declared_pair(owner, text, bg, 3.0, side, out);
        }

        // The activity stream and the composer: each colour on what it is drawn on, checked
        // when either is set, and owned by the first of the two the theme sets.
        let named = |at: usize, default: (Rgb, &'static str)| match part(at) {
            Some(c) => (c, PART_TABLE[at].name),
            None => default,
        };
        let mut pair = |text_at: usize,
                        text: (Rgb, &'static str),
                        on_at: Option<usize>,
                        on: (Rgb, &'static str),
                        min: f64| {
            let owner = if part(text_at).is_some() {
                PART_TABLE[text_at].name
            } else if let Some(at) = on_at.filter(|at| part(*at).is_some()) {
                PART_TABLE[at].name
            } else {
                return;
            };
            let on = on_at.map_or(on, |at| named(at, on));
            check_declared_pair(owner, named(text_at, text), on, min, side, out);
        };
        let fg1 = (palette.get(Token::Fg1), "fg-1");
        let accent = (accent, "accent");
        let accent_text = (palette.get(Token::AccentText), "accent-text");
        let line2 = (palette.get(Token::Line2), "line-2");
        let activity_inset = named(ACTIVITY_INSET, ink2);
        for (text_at, text) in [
            (ACTIVITY_ACTOR, fg),
            (ACTIVITY_TEXT, fg1),
            (ACTIVITY_META, fg2),
            (ACTIVITY_TIME, fg3),
        ] {
            pair(text_at, text, Some(ACTIVITY_CARD), card, 4.5);
        }
        for (text_at, text) in [(ACTIVITY_TEXT, fg1), (ACTIVITY_TIME, fg3)] {
            pair(text_at, text, Some(ACTIVITY_INSET), ink2, 4.5);
        }
        pair(
            ACTIVITY_TRACK_FILL,
            accent,
            Some(ACTIVITY_TRACK),
            line2,
            3.0,
        );
        // The play button is a tint of the accent on the tinted block unless its fill is set.
        pair(
            ACTIVITY_PLAY_FG,
            accent_text,
            Some(ACTIVITY_PLAY),
            activity_inset,
            3.0,
        );
        pair(DIVIDER_FG, fg2, None, page, 4.5);
        for (text_at, text, min) in [
            (COMPOSER_KIND_FG, fg1, 4.5),
            (COMPOSER_KIND_CURRENT_FG, fg, 4.5),
            (COMPOSER_KIND_ICON, fg3, 3.0),
            (COMPOSER_KIND_CURRENT, accent, 3.0),
        ] {
            pair(text_at, text, Some(COMPOSER_FILL), card, min);
        }

        // A radial's figure on a card, and strong text on the page and on a card.
        pair(RADIAL_FG, fg, None, card, 4.5);
        pair(STRONG_FG, fg, None, page, 4.5);
        pair(STRONG_FG, fg, None, card, 4.5);
    }

    /// `;--name:colour` for each plain role, part role and tone set, `light-dark()` when the
    /// palettes differ.
    pub(crate) fn css(&self, out: &mut String) {
        for (_, role, pair) in self.values().filter(|(at, _, _)| *at < INVERSE) {
            let _ = write!(out, ";--{}:", role.name);
            write_colour(out, pair);
        }
        for (_, role, pair) in self.part_values() {
            let _ = write!(out, ";--{}:", role.name);
            write_colour(out, pair);
        }
        if self.parts[3].is_some() && self.parts[5].is_none() {
            out.push_str(";--button-active:var(--button-hover)");
        }
        if self.parts[2].is_some() && self.parts[7].is_none() {
            out.push_str(";--button-active-fg:var(--button-fg)");
        }
        if self.parts[8].is_some() && self.parts[9].is_none() {
            out.push_str(";--primary-active:var(--primary-hover)");
        }
        if self.has_disabled_field() {
            out.push_str(";--field-disabled-opacity:1");
        }
        self.tones.css(out);
    }

    /// The custom properties it sets on the theme's block, which a part of the page drawn
    /// in another theme must not inherit.
    pub(crate) fn names(&self) -> impl Iterator<Item = String> + '_ {
        let plain = self
            .values()
            .filter(|(at, _, _)| *at < INVERSE)
            .map(|(_, role, _)| role.name.to_owned());
        let parts = self.part_values().map(|(_, role, _)| role.name.to_owned());
        let button_active = (self.parts[3].is_some() && self.parts[5].is_none())
            .then(|| "button-active".to_owned());
        let button_active_fg = (self.parts[2].is_some() && self.parts[7].is_none())
            .then(|| "button-active-fg".to_owned());
        let primary_active = (self.parts[8].is_some() && self.parts[9].is_none())
            .then(|| "primary-active".to_owned());
        let opacity = self
            .has_disabled_field()
            .then(|| "field-disabled-opacity".to_owned());
        plain
            .chain(parts)
            .chain(button_active)
            .chain(button_active_fg)
            .chain(primary_active)
            .chain(opacity)
            .chain(self.tones.names())
    }

    /// The inverse surface's block for the theme `key`, or nothing when it sets no part.
    /// The surface's scheme is flipped, so `light-dark()` there picks its second colour on a
    /// light page: each colour is written in the other order.
    pub(crate) fn inverse_css(&self, key: &str, spec: &ThemeSpec, out: &mut String) {
        if !self.has_inverse() {
            return;
        }
        let _ = write!(out, ":where([data-theme={key}] [data-inverse]){{");
        let mut first = true;
        let mut put = |out: &mut String, name: &str, pair: Pair| {
            let _ = write!(out, "{}--{name}:", if first { "" } else { ";" });
            first = false;
            write_colour(out, (pair.1, pair.0));
        };
        for at in INVERSE..ROLES {
            let Some(pair) = self.plain[at] else { continue };
            let (tokens, roles) = inverse_tokens(at);
            for token in tokens {
                put(out, token.name(), pair);
            }
            for role in roles {
                put(out, TABLE[*role].name, pair);
            }
        }
        // What the accent moves toward on hover follows the text on it.
        if self.plain[INVERSE].is_some() || self.plain[INVERSE + 3].is_some() {
            let light = self.inside(spec, Side::Light).0.hover_mix();
            let dark = self.inside(spec, Side::Dark).0.hover_mix();
            put(out, "hover-mix", (light, dark));
        }
        out.push_str("}\n");
    }

    /// Its part of the short form: `-r` for plain and inverse roles, `-p` for grouped part roles,
    /// and `-o` for tones. Each segment is omitted when empty.
    pub(crate) fn form(&self, out: &mut String) {
        if self.plain.iter().any(Option::is_some) {
            out.push_str("-r");
            let mut set: Vec<_> = self.values().collect();
            set.sort_by_key(|(_, role, _)| role.key);
            for (_, role, (light, dark)) in set {
                out.push(role.key);
                light.write_digits(out);
                dark.write_digits(out);
            }
        }
        if self.parts.iter().any(Option::is_some) {
            out.push_str("-p");
            let mut set: Vec<_> = self.part_values().collect();
            set.sort_by_key(|(_, role, _)| (role.group, role.key));
            for (_, role, (light, dark)) in set {
                out.push(role.group);
                out.push(role.key);
                light.write_digits(out);
                dark.write_digits(out);
            }
        }
        self.tones.form(out);
    }

    /// Reads the short form's `-r` roles (the text after `-r`) into a fresh [`Roles`].
    #[cfg(test)]
    pub(crate) fn read_form(text: &str) -> Option<Self> {
        let mut roles = Self::new();
        roles.read_plain_form(text)?;
        Some(roles)
    }

    /// Reads the short form's `-r` segment (the text after `-r`) into `self`. `None` for
    /// anything but roles in key order, each with twelve lower-case hex digits.
    pub(crate) fn read_plain_form(&mut self, text: &str) -> Option<()> {
        if text.is_empty() || self.plain.iter().any(Option::is_some) {
            return None;
        }
        let mut rest = text;
        let mut last = None;
        while let Some(key) = rest.chars().next() {
            if last.is_some_and(|last| key <= last) {
                return None;
            }
            last = Some(key);
            let at = TABLE.iter().position(|role| role.key == key)?;
            let digits = rest.get(key.len_utf8()..key.len_utf8() + 12)?;
            if !digits
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return None;
            }
            let read = |from: usize| u32::from_str_radix(&digits[from..from + 6], 16).ok();
            self.plain[at] = Some((Rgb::hex(read(0)?), Rgb::hex(read(6)?)));
            rest = &rest[key.len_utf8() + 12..];
        }
        Some(())
    }

    /// Reads the short form's `-p` segment (the text after `-p`) into `self`. `None` for
    /// anything but two-letter keys in order, each with twelve lower-case hex digits.
    pub(crate) fn read_parts_form(&mut self, text: &str) -> Option<()> {
        if text.is_empty() || self.parts.iter().any(Option::is_some) {
            return None;
        }
        let mut rest = text;
        let mut last: Option<(char, char)> = None;
        while let Some(group) = rest.chars().next() {
            let key = rest.get(1..)?.chars().next()?;
            let pair_key = (group, key);
            if last.is_some_and(|last| pair_key <= last) {
                return None;
            }
            last = Some(pair_key);
            let at = PART_TABLE
                .iter()
                .position(|role| role.group == group && role.key == key)?;
            let digits = rest.get(2..14)?;
            if !digits
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return None;
            }
            let read = |from: usize| u32::from_str_radix(&digits[from..from + 6], 16).ok();
            self.parts[at] = Some((Rgb::hex(read(0)?), Rgb::hex(read(6)?)));
            rest = &rest[14..];
        }
        Some(())
    }

    /// Reads the short form's `-o` segment (the text after `-o`) into `self`.
    pub(crate) fn read_tones_form(&mut self, text: &str) -> Option<()> {
        if !self.tones.is_empty() {
            return None;
        }
        self.tones = Tones::read_form(text)?;
        Some(())
    }

    /// Its stored form: each role by its property name, with its light and dark colours, and
    /// `tones` when set.
    pub(crate) fn json(&self) -> Value {
        let mut map = Map::new();
        let mut insert_pair = |name: &str, (light, dark): Pair| {
            let mut pair = Map::new();
            pair.insert("light".to_owned(), Value::String(light.to_hex()));
            pair.insert("dark".to_owned(), Value::String(dark.to_hex()));
            map.insert(name.to_owned(), Value::Object(pair));
        };
        for (_, role, pair) in self.values() {
            insert_pair(role.name, pair);
        }
        for (_, role, pair) in self.part_values() {
            insert_pair(role.name, pair);
        }
        if !self.tones.is_empty() {
            map.insert(TONES_KEY.to_owned(), self.tones.json());
        }
        Value::Object(map)
    }

    /// Every field of stored roles, under `at`, in the order [`json`](Self::json) writes them:
    /// the roles by [`TABLE`], the part roles by [`PART_TABLE`], then the tones.
    pub(crate) fn field_entries(at: &str, out: &mut Vec<Entry>) {
        for name in TABLE
            .iter()
            .map(|role| role.name)
            .chain(PART_TABLE.iter().map(|role| role.name))
        {
            out.push((
                ThemeFieldGroup::Role,
                format!("{at}.{name}"),
                ThemeFieldKind::ColourPair,
            ));
        }
        Tones::field_entries(&format!("{at}.{TONES_KEY}"), out);
    }

    /// Reads stored roles, naming each field that is wrong under `roles.`.
    pub(crate) fn from_json(value: &Value, errors: &mut Vec<(String, String)>) -> Self {
        let mut roles = Self::new();
        let Value::Object(map) = value else {
            errors.push((
                "roles".to_owned(),
                "Give the roles by name, each with a light and a dark colour.".to_owned(),
            ));
            return roles;
        };
        for (name, value) in map {
            if name == TONES_KEY {
                roles.tones = Tones::from_json(value, errors);
                continue;
            }
            let at = format!("roles.{}", super::codec::clip(name));
            if let Some(index) = TABLE.iter().position(|role| role.name == name) {
                if let Some(pair) = read_json_pair(value, &at, errors) {
                    roles.plain[index] = Some(pair);
                }
            } else if let Some(index) = PART_TABLE.iter().position(|role| role.name == name) {
                if let Some(pair) = read_json_pair(value, &at, errors) {
                    roles.parts[index] = Some(pair);
                }
            } else {
                errors.push((at, "This is not a colour role.".to_owned()));
            }
        }
        roles
    }

    /// The roles as Rust: `Roles::new()` and a call for each role, part group and tone set.
    pub(crate) fn rust(&self) -> String {
        let mut out = String::from("Roles::new()");
        let call = |out: &mut String, method: &str, (light, dark): Pair| {
            let _ = write!(
                out,
                ".{method}(rgb(0x{:06x}), rgb(0x{:06x}))",
                light.to_u32(),
                dark.to_u32()
            );
        };
        for (_, role, pair) in self.values().filter(|(at, _, _)| *at < INVERSE) {
            out.push_str("\n        ");
            call(&mut out, role.method, pair);
        }
        if self.has_inverse() {
            out.push_str("\n        .inverse(Inverse::new()");
            for (_, role, pair) in self.values().filter(|(at, _, _)| *at >= INVERSE) {
                out.push_str("\n            ");
                call(&mut out, role.method, pair);
            }
            out.push(')');
        }
        for (start, len, builder, setter) in PART_GROUPS {
            let end = start + len;
            if self.parts[start..end].iter().all(Option::is_none) {
                continue;
            }
            let _ = write!(out, "\n        .{setter}({builder}::new()");
            for (role, part) in PART_TABLE[start..end].iter().zip(&self.parts[start..end]) {
                let Some(pair) = *part else { continue };
                out.push_str("\n            ");
                call(&mut out, role.method, pair);
            }
            out.push(')');
        }
        if !self.tones.is_empty() {
            let _ = write!(out, "\n        .tones({})", self.tones.rust());
        }
        out
    }

    /// The names a Rust export of them uses from the theme module.
    pub(crate) fn rust_names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self.has_inverse() {
            names.push("Inverse");
        }
        for (start, len, builder, _) in PART_GROUPS {
            if self.parts[start..start + len].iter().any(Option::is_some) {
                names.push(builder);
            }
        }
        names.extend(self.tones.rust_names());
        if !self.is_default() {
            names.push("Roles");
        }
        names
    }
}

/// The colour of `pair` a page in `side`'s mode shows.
const fn pick(pair: Pair, side: Side) -> Rgb {
    match side {
        Side::Light => pair.0,
        Side::Dark => pair.1,
    }
}

/// The other palette.
const fn other(side: Side) -> Side {
    match side {
        Side::Light => Side::Dark,
        Side::Dark => Side::Light,
    }
}

/// `light-dark(light,dark)`, or the one colour when both agree.
pub(crate) fn write_colour(out: &mut String, (light, dark): Pair) {
    if light == dark {
        dark.write_hex(out);
    } else {
        out.push_str("light-dark(");
        light.write_hex(out);
        out.push(',');
        dark.write_hex(out);
        out.push(')');
    }
}

/// Checks one declared pair, recording an error under `owner` when its contrast falls short.
fn check_declared_pair(
    owner: &str,
    (text, text_name): (Rgb, &str),
    (on, on_name): (Rgb, &str),
    min: f64,
    side: Side,
    out: &mut Vec<(String, String)>,
) {
    let ratio = text.contrast(on);
    if ratio >= min {
        return;
    }
    let kind = if min >= 4.5 {
        "text needs 4.5:1."
    } else {
        "needs 3:1."
    };
    let what = format!(
        "{text_name} on {on_name} is {ratio:.2}:1 in {}; {kind}",
        side.as_str()
    );
    if !out.iter().any(|(a, w)| a == owner && *w == what) {
        out.push((owner.to_owned(), what));
    }
}

/// The tokens a legacy plain role stands in for, each once.
const STANDS_FOR: [Token; 6] = [
    Token::Ink1,
    Token::Ink2,
    Token::Ink3,
    Token::Fg,
    Token::Fg2,
    Token::Fg3,
];

/// Measures every text pair that draws a token a legacy role stands in for, with each choice of
/// the roles that could be in its place (the token itself among them), and records each that
/// falls short. Inside the inverse surface (`inverse` is the roles it comes from), every
/// text pair is measured, since its palette is new.
fn check(
    palette: &Palette,
    plain: &[Option<Rgb>; INVERSE],
    side: Side,
    inverse: Option<&Roles>,
    out: &mut Vec<(String, String)>,
) {
    for pair in pairs::pairs()
        .iter()
        .filter(|pair| pair.kind == PairKind::Text)
    {
        let drawn: Vec<Token> = STANDS_FOR
            .into_iter()
            .filter(|token| pairs::draws(pair.text, *token) || pairs::draws(pair.on, *token))
            .collect();
        // For each token drawn, what may stand in its place: the token, then each legacy role set.
        let options: Vec<Vec<Option<usize>>> = drawn
            .iter()
            .map(|token| {
                std::iter::once(None)
                    .chain(
                        (0..INVERSE)
                            .filter(|at| {
                                TABLE[*at].stands_for == *token
                                    && !TABLE[*at].decorative
                                    && !TABLE[*at].declared
                                    && plain[*at].is_some()
                            })
                            .map(Some),
                    )
                    .collect()
            })
            .collect();
        let combos: usize = options.iter().map(Vec::len).product();
        for combo in 0..combos {
            let mut chosen = Vec::with_capacity(drawn.len());
            let mut rest = combo;
            for choices in &options {
                chosen.push(choices[rest % choices.len()]);
                rest /= choices.len();
            }
            if inverse.is_none() && chosen.iter().all(Option::is_none) {
                continue;
            }
            let mut measured = *palette;
            let mut names: Vec<(&str, &str)> = Vec::new();
            for (token, role) in drawn.iter().zip(&chosen) {
                if let Some(at) = role {
                    measured.set(*token, plain[*at].unwrap_or(Rgb::BLACK));
                    names.push((token.name(), TABLE[*at].name));
                }
            }
            let ratio = pair.ratio(&measured, side);
            if ratio >= pair.min {
                continue;
            }
            let (text, on) = (
                named(pair.text, &names, inverse),
                named(pair.on, &names, inverse),
            );
            // Inside the inverse surface, a pair is the part's that draws it, else the
            // surface's; elsewhere, the first role in it.
            let part = inverse.and_then(|roles| {
                [pair.text, pair.on].into_iter().find_map(|paint| {
                    Token::ALL
                        .into_iter()
                        .filter(|token| pairs::draws(paint, *token))
                        .find_map(|token| roles.part_of(token))
                })
            });
            let at = match inverse {
                Some(_) => part.unwrap_or("inverse"),
                None => names.first().map_or("inverse", |(_, role)| *role),
            };
            let what = format!(
                "{text} on {on} is {ratio:.2}:1 in {}{}; text needs {}:1.",
                side.as_str(),
                if inverse.is_some() {
                    ", on the inverse surface"
                } else {
                    ""
                },
                pair.min
            );
            if !out.iter().any(|(a, w)| a == at && *w == what) {
                out.push((at.to_owned(), what));
            }
        }
    }
}

/// A paint in words, each token a role stands in for called by the role. Inside the inverse
/// surface, each token one of its parts sets is called by the part.
fn named(paint: pairs::Paint, names: &[(&str, &str)], inverse: Option<&Roles>) -> String {
    paint
        .describe()
        .split(' ')
        .map(|word| {
            if let Some((_, role)) = names.iter().find(|(token, _)| *token == word) {
                return (*role).to_owned();
            }
            if let Some(part) = inverse
                .and_then(|roles| Token::from_name(word).and_then(|token| roles.part_of(token)))
            {
                return part.to_owned();
            }
            word.to_owned()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::theme::{Hue, Theme, ToneColours};

    fn design() -> Roles {
        Roles::new()
            .card(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
            .field(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
            .ghost_text(Rgb::hex(0x0a0a0a), Rgb::hex(0xe9efeb))
            .shell_muted(Rgb::hex(0x5e5e5a), Rgb::hex(0xa9b5ae))
            .segment_track(Rgb::hex(0xefefec), Rgb::hex(0x111714))
            .segment_on(Rgb::hex(0xffffff), Rgb::hex(0x16201b))
            .selected_row(Rgb::hex(0xf6f9fe), Rgb::hex(0x16201b))
            .inverse(
                Inverse::new()
                    .surface(Rgb::hex(0x0a0a0a), Rgb::hex(0xffffff))
                    .raised(Rgb::hex(0x161615), Rgb::hex(0xf2f2f0))
                    .line(Rgb::hex(0x2a2a28), Rgb::hex(0xc4c4bf))
                    .text(Rgb::hex(0xffffff), Rgb::hex(0x0a0a0a))
                    .muted(Rgb::hex(0xb5b5b0), Rgb::hex(0x3d3d3a)),
            )
    }

    /// Every plain role, inverse part, grouped part role and tone colour set to readable values.
    pub(crate) fn every_role_and_tone() -> Roles {
        let light_surface = Rgb::hex(0xf7f8f7);
        let dark_surface = Rgb::hex(0x0f1411);
        let light_fg = Rgb::hex(0x0a0e0c);
        let dark_fg = Rgb::hex(0xe9efeb);
        let light_accent = Rgb::hex(0x0b5cad);
        let dark_accent = Rgb::hex(0x93c5fd);
        let light_line = Rgb::hex(0xc8cecb);
        let dark_line = Rgb::hex(0x2a3530);

        let mut tones = Tones::new();
        let tone_colours = ToneColours::new()
            .fill(Rgb::hex(0xeff6ff), Rgb::hex(0x172554))
            .ink(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
            .dot(Rgb::hex(0x2563eb), Rgb::hex(0x60a5fa))
            .text(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd));
        for hue in Hue::ALL {
            tones = tones.hue(hue, tone_colours);
        }
        tones = tones
            .info(Hue::Cyan)
            .success(Hue::Blue)
            .warning(Hue::Orange)
            .danger(Hue::Pink)
            .neutral(Hue::Gray);

        design()
            .nav_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
            .nav_text_current(Rgb::hex(0x0b4ea2), Rgb::hex(0x93c5fd))
            .breadcrumb_separator(light_line, dark_line)
            .link(light_accent, dark_accent)
            .nav_icon(light_accent, dark_accent)
            .buttons(
                ButtonRoles::new()
                    .fill(Rgb::hex(0xe5e8e6), Rgb::hex(0x16201b))
                    .line(light_line, dark_line)
                    .text(light_fg, dark_fg)
                    .hover_fill(Rgb::hex(0xdbe0dd), Rgb::hex(0x1f2d26))
                    .hover_line(Rgb::hex(0xaeb6b2), Rgb::hex(0x3a4741))
                    .active_fill(Rgb::hex(0xd0d6d2), Rgb::hex(0x283a31))
                    .active_line(Rgb::hex(0x8a968f), Rgb::hex(0x4a5b53))
                    .active_text(light_fg, dark_fg)
                    .primary_hover(Rgb::hex(0x096835), Rgb::hex(0x5ee08f))
                    .primary_active(Rgb::hex(0x07552b), Rgb::hex(0x7be8a5))
                    .outline_line(light_line, dark_line)
                    .outline_fill(Rgb::hex(0xffffff), Rgb::hex(0x0a0e0c))
                    .outline_text(light_fg, dark_fg)
                    .outline_hover_fill(Rgb::hex(0xeff1f0), Rgb::hex(0x111714))
                    .destructive_fill(Rgb::hex(0xfee2e2), Rgb::hex(0x450a0a))
                    .destructive_text(Rgb::hex(0x991b1b), Rgb::hex(0xfca5a5))
                    .destructive_hover_fill(Rgb::hex(0xfecaca), Rgb::hex(0x7f1d1d)),
            )
            .fields(
                FieldRoles::new()
                    .placeholder(Rgb::hex(0x55615b), Rgb::hex(0x8a968f))
                    .required(Rgb::hex(0x9e2119), Rgb::hex(0xff6b6b))
                    .focus_line(light_accent, dark_accent)
                    .focus_halo(Rgb::hex(0xbfdbfe), Rgb::hex(0x1e3a8a))
                    .invalid_line(Rgb::hex(0xb91c1c), Rgb::hex(0xf87171))
                    .invalid_ring(Rgb::hex(0xfecaca), Rgb::hex(0x7f1d1d))
                    .readonly_fill(Rgb::hex(0xeff1f0), Rgb::hex(0x111714))
                    .disabled_fill(Rgb::hex(0xf3f4f6), Rgb::hex(0x18201c))
                    .disabled_line(light_line, dark_line)
                    .disabled_text(Rgb::hex(0x6b7280), Rgb::hex(0x8a968f)),
            )
            .tables(
                TableRoles::new()
                    .head_fill(light_surface, dark_surface)
                    .head_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae)),
            )
            .shell(
                ShellRoles::new()
                    .sidebar_line(light_line, dark_line)
                    .group_label(Rgb::hex(0x55615b), Rgb::hex(0x8a968f))
                    .group_rule(light_line, dark_line)
                    .current_fill(Rgb::hex(0xe5e8e6), Rgb::hex(0x16201b))
                    .count_fill(Rgb::hex(0xe5e8e6), Rgb::hex(0x16201b))
                    .count_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
                    .record_line(light_line, dark_line),
            )
            .feedback(
                FeedbackRoles::new()
                    .toast_fill(Rgb::hex(0xf7f8f7), Rgb::hex(0x111714))
                    .empty_media_fill(Rgb::hex(0xeff1f0), Rgb::hex(0x16201b))
                    .empty_media_text(light_fg, dark_fg)
                    .empty_media_line(light_line, dark_line)
                    .alert_fill(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
                    .alert_line(light_line, dark_line)
                    .alert_title_text(light_fg, dark_fg),
            )
            .chips(
                ChipRoles::new()
                    .fill(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
                    .line(light_line, dark_line)
                    .text(light_fg, dark_fg)
                    .count(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
                    .current_fill(Rgb::hex(0xe5e8e6), Rgb::hex(0x16201b))
                    .current_line(Rgb::hex(0xaeb6b2), Rgb::hex(0x3a4741))
                    .current_count(light_accent, dark_accent)
                    .check(light_accent, dark_accent)
                    .current_text(light_fg, dark_fg),
            )
            .activity(
                ActivityRoles::new()
                    .card_fill(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
                    .card_line(light_line, dark_line)
                    .actor(light_fg, dark_fg)
                    .text(Rgb::hex(0x1c2420), Rgb::hex(0xcfd8d3))
                    .meta(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
                    .time(Rgb::hex(0x55615b), Rgb::hex(0x8a968f))
                    .inset_fill(Rgb::hex(0xeff1f0), Rgb::hex(0x111714))
                    .track(light_line, dark_line)
                    .track_fill(light_accent, dark_accent)
                    .files_line(light_line, dark_line)
                    .file_hover(Rgb::hex(0xeff1f0), Rgb::hex(0x111714))
                    .play_fill(Rgb::hex(0xdbeafe), Rgb::hex(0x172554))
                    .play_text(light_accent, dark_accent)
                    .divider_line(light_line, dark_line)
                    .divider_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae)),
            )
            .composer(
                ComposerRoles::new()
                    .fill(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
                    .line(light_line, dark_line)
                    .kind_text(Rgb::hex(0x1c2420), Rgb::hex(0xcfd8d3))
                    .kind_icon(Rgb::hex(0x55615b), Rgb::hex(0x8a968f))
                    .current_mark(light_accent, dark_accent)
                    .current_text(light_fg, dark_fg)
                    .locked_text(Rgb::hex(0x8a968f), Rgb::hex(0x55615b)),
            )
            .record(
                RecordRoles::new()
                    .avatar_ring(light_accent, dark_accent)
                    .success_mark(Rgb::hex(0x15803d), Rgb::hex(0x4ade80))
                    .steps_fill(light_surface, dark_surface)
                    .fact_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
                    .fact_icon(Rgb::hex(0x55615b), Rgb::hex(0x8a968f))
                    .pip_lit(Rgb::hex(0xc2410c), Rgb::hex(0xfb923c))
                    .pip_empty(Rgb::hex(0x8a968f), Rgb::hex(0x55615b))
                    .callout_line(light_line, dark_line)
                    .radial_text(light_fg, dark_fg),
            )
            .tabs(
                TabRoles::new()
                    .text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
                    .hover_text(light_fg, dark_fg)
                    .current_text(light_fg, dark_fg)
                    .current_line(light_accent, dark_accent)
                    .hover_line(light_line, dark_line)
                    .count_fill(Rgb::hex(0xe5e8e6), Rgb::hex(0x16201b))
                    .count_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
                    .current_count_fill(light_fg, dark_fg)
                    .current_count_text(Rgb::hex(0xffffff), Rgb::hex(0x0a0e0c)),
            )
            .text(TextRoles::new().strong(light_fg, dark_fg))
            .tones(tones)
    }

    #[test]
    fn fields_lists_every_role_and_part_role() {
        let roles = crate::theme::fields()
            .iter()
            .filter(|field| field.group == ThemeFieldGroup::Role)
            .count();
        assert_eq!(roles, ROLES + PART_ROLES);
    }

    #[test]
    fn every_role_has_a_unique_name_and_key() {
        for (at, role) in TABLE.iter().enumerate() {
            assert!(
                !TABLE[..at]
                    .iter()
                    .any(|other| other.name == role.name || other.key == role.key)
            );
        }
        assert_eq!(TABLE[INVERSE].name, "inverse");
        for (at, role) in PART_TABLE.iter().enumerate() {
            assert!(
                !PART_TABLE[..at].iter().any(|other| other.name == role.name
                    || (other.group == role.group && other.key == role.key)),
                "{}",
                role.name
            );
            assert!(
                !TABLE.iter().any(|other| other.name == role.name),
                "{}",
                role.name
            );
        }
    }

    #[test]
    fn the_roles_of_a_light_design_read_in_both_palettes() {
        let errors = design().errors(Theme::NAVREE.spec());
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn every_new_role_reaches_the_sheet_and_round_trips() {
        let roles = every_role_and_tone();
        let errors = roles.errors(Theme::NAVREE.spec());
        assert!(errors.is_empty(), "{errors:?}");

        let mut css = String::new();
        roles.css(&mut css);
        for role in &TABLE[..INVERSE] {
            assert!(
                css.contains(&format!(";--{}:", role.name)),
                "{} missing from {css}",
                role.name
            );
        }
        for role in &PART_TABLE {
            assert!(
                css.contains(&format!(";--{}:", role.name)),
                "{} missing from {css}",
                role.name
            );
        }
        assert!(css.contains(";--field-disabled-opacity:1"), "{css}");
        assert!(css.contains(";--tone-blue-fill:"), "{css}");

        let mut form = String::new();
        roles.form(&mut form);
        let expected_len = Roles::PLAIN_FORM_MOST + Roles::PARTS_FORM_MOST + Tones::FORM_MOST;
        assert_eq!(form.len(), expected_len, "{form}");

        let mut parts = form[1..].split('-');
        let mut back = Roles::new();
        for segment in parts.by_ref() {
            match segment.chars().next().unwrap() {
                'r' => back.read_plain_form(&segment[1..]).unwrap(),
                'p' => back.read_parts_form(&segment[1..]).unwrap(),
                'o' => back.read_tones_form(&segment[1..]).unwrap(),
                other => panic!("unexpected segment {other}"),
            }
        }
        assert_eq!(back, roles);

        let mut json_errors = Vec::new();
        assert_eq!(Roles::from_json(&roles.json(), &mut json_errors), roles);
        assert!(json_errors.is_empty(), "{json_errors:?}");
    }

    #[test]
    fn nav_text_current_in_dark_blue_with_inverse_surface_passes() {
        // Dark blue current nav item in light mode (fails against 30% accent tint of date ranges
        // and used to fail inside a dark inverse surface when inverse didn't reset nav-fg-current).
        let roles = Roles::new()
            .nav_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
            .nav_text_current(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
            .inverse(
                Inverse::new()
                    .surface(Rgb::hex(0x0a0a0a), Rgb::hex(0xffffff))
                    .raised(Rgb::hex(0x161615), Rgb::hex(0xf2f2f0))
                    .line(Rgb::hex(0x2a2a28), Rgb::hex(0xc4c4bf))
                    .text(Rgb::hex(0xffffff), Rgb::hex(0x0a0a0a))
                    .muted(Rgb::hex(0xb5b5b0), Rgb::hex(0x3d3d3a)),
            );
        let errors = roles.errors(Theme::NAVREE.spec());
        assert!(errors.is_empty(), "{errors:?}");
        // Inverse CSS explicitly resets nav-fg and nav-fg-current inside [data-inverse].
        let mut scope = String::new();
        roles.inverse_css("cabc", Theme::NAVREE.spec(), &mut scope);
        assert!(
            scope.contains(";--nav-fg-current:light-dark(#0a0a0a,#ffffff)"),
            "{scope}"
        );
        assert!(
            scope.contains(";--nav-fg:light-dark(#3d3d3a,#b5b5b0)"),
            "{scope}"
        );
        assert!(
            scope.contains(";--nav-icon:light-dark(#3d3d3a,#b5b5b0)"),
            "{scope}"
        );
    }

    #[test]
    fn nav_icon_checks_at_three_to_one_against_sidebar_and_hover() {
        let spec = Theme::NAVREE.spec();
        // ~4:1 on ink-1 and ink-2 in both palettes: below 4.5:1, passes 3:1.
        let passes = Roles::new()
            .nav_icon(Rgb::hex(0x767676), Rgb::hex(0x767676))
            .errors(spec);
        assert!(passes.is_empty(), "{passes:?}");

        // Too faint in light mode: refused against both ink-1 and ink-2 at 3:1.
        let faint_light = Roles::new()
            .nav_icon(Rgb::hex(0xbbbbbb), Rgb::hex(0x93c5fd))
            .errors(spec);
        assert!(
            faint_light.iter().any(|(at, what)| at == "nav-icon"
                && what.contains("on ink-1")
                && what.contains("3:1")),
            "{faint_light:?}"
        );
        assert!(
            faint_light.iter().any(|(at, what)| at == "nav-icon"
                && what.contains("on ink-2")
                && what.contains("3:1")),
            "{faint_light:?}"
        );

        // Passes ink-1 (3.07:1) but falls short on hover ink-2 (2.89:1) in light mode.
        let hover_only = Roles::new()
            .nav_icon(Rgb::hex(0x8e8e8e), Rgb::hex(0x93c5fd))
            .errors(spec);
        assert!(
            hover_only.iter().any(|(at, what)| at == "nav-icon"
                && what.contains("on ink-2")
                && what.contains("3:1")),
            "{hover_only:?}"
        );
        assert!(
            !hover_only.iter().any(|(_, what)| what.contains("on ink-1")),
            "{hover_only:?}"
        );

        // Too dark in dark mode: refused in dark.
        let faint_dark = Roles::new()
            .nav_icon(Rgb::hex(0x0b5cad), Rgb::hex(0x333333))
            .errors(spec);
        assert!(
            faint_dark.iter().any(|(at, what)| at == "nav-icon"
                && what.contains("in dark")
                && what.contains("3:1")),
            "{faint_dark:?}"
        );
    }

    #[test]
    fn part_roles_that_fail_contrast_are_refused_by_name() {
        let spec = Theme::NAVREE.spec();
        // Button text too pale on default button fill.
        let errs = Roles::new()
            .buttons(ButtonRoles::new().text(Rgb::hex(0xcccccc), Rgb::hex(0xe9efeb)))
            .errors(spec);
        assert!(errs.iter().any(|(at, _)| at == "button-fg"), "{errs:?}");

        // Invalid border too faint on field (< 3:1).
        let errs = Roles::new()
            .fields(FieldRoles::new().invalid_line(Rgb::hex(0xeeeeee), Rgb::hex(0xf87171)))
            .errors(spec);
        assert!(
            errs.iter()
                .any(|(at, what)| at == "invalid-line" && what.contains("3:1")),
            "{errs:?}"
        );

        // Disabled text below 3:1 is refused, while 3.2:1 passes (exempt from 4.5:1).
        let fail_disabled = Roles::new()
            .fields(
                FieldRoles::new()
                    .disabled_fill(Rgb::hex(0xf5f5f5), Rgb::hex(0x18201c))
                    .disabled_text(Rgb::hex(0xd0d0d0), Rgb::hex(0x8a968f)),
            )
            .errors(spec);
        assert!(
            fail_disabled
                .iter()
                .any(|(at, what)| at == "field-disabled-fg" && what.contains("3:1")),
            "{fail_disabled:?}"
        );
        let pass_disabled = Roles::new()
            .fields(
                FieldRoles::new()
                    .disabled_fill(Rgb::hex(0xffffff), Rgb::hex(0x101412))
                    .disabled_text(Rgb::hex(0x8a8a8a), Rgb::hex(0x707874)),
            )
            .errors(spec);
        assert!(pass_disabled.is_empty(), "{pass_disabled:?}");

        // Decorative roles (e.g. button line, sidebar line) are never refused.
        let decorative = Roles::new()
            .buttons(ButtonRoles::new().line(Rgb::WHITE, Rgb::BLACK))
            .shell(
                ShellRoles::new()
                    .sidebar_line(Rgb::WHITE, Rgb::BLACK)
                    .group_rule(Rgb::WHITE, Rgb::BLACK)
                    .record_line(Rgb::WHITE, Rgb::BLACK),
            )
            .errors(spec);
        assert!(decorative.is_empty(), "{decorative:?}");

        // Failing link, table head, toast, empty-media, chip roles are named.
        let errs = Roles::new()
            .link(Rgb::hex(0xdddddd), Rgb::hex(0x93c5fd))
            .errors(spec);
        assert!(errs.iter().any(|(at, _)| at == "link"), "{errs:?}");

        let errs = Roles::new()
            .tables(TableRoles::new().head_text(Rgb::hex(0xdddddd), Rgb::hex(0xe9efeb)))
            .errors(spec);
        assert!(errs.iter().any(|(at, _)| at == "table-head-fg"), "{errs:?}");

        let errs = Roles::new()
            .feedback(FeedbackRoles::new().toast_fill(Rgb::hex(0x808080), Rgb::hex(0x111714)))
            .errors(spec);
        assert!(errs.iter().any(|(at, _)| at == "toast"), "{errs:?}");

        let errs = Roles::new()
            .feedback(FeedbackRoles::new().empty_media_text(Rgb::hex(0xe5e5e5), Rgb::hex(0xe9efeb)))
            .errors(spec);
        assert!(
            errs.iter()
                .any(|(at, what)| at == "empty-media-fg" && what.contains("3:1")),
            "{errs:?}"
        );

        let errs = Roles::new()
            .chips(ChipRoles::new().current_count(Rgb::hex(0xdddddd), Rgb::hex(0x93c5fd)))
            .errors(spec);
        assert!(
            errs.iter().any(|(at, _)| at == "chip-current-count"),
            "{errs:?}"
        );
    }

    #[test]
    fn roles_write_their_colours_and_read_them_back() {
        let roles = design();
        let mut css = String::new();
        roles.css(&mut css);
        assert!(
            css.starts_with(";--card:light-dark(#ffffff,#0f1411);"),
            "{css}"
        );
        assert!(
            !css.contains("inverse"),
            "the inverse parts are written in their scope"
        );
        let mut scope = String::new();
        roles.inverse_css("cabc", Theme::NAVREE.spec(), &mut scope);
        assert!(
            scope.starts_with(
                ":where([data-theme=cabc] [data-inverse]){--ink-0:light-dark(#ffffff,#0a0a0a);"
            ),
            "the surface's scheme is flipped, so its colours swap: {scope}"
        );
        assert!(
            scope.contains(";--card:light-dark(#ffffff,#0a0a0a)"),
            "{scope}"
        );
        assert!(
            scope.contains(";--accent:light-dark(#0a0a0a,#ffffff)"),
            "{scope}"
        );
        let mut form = String::new();
        roles.form(&mut form);
        assert!(form.starts_with("-raffffff0f1411b"), "{form}");
        assert_eq!(Roles::read_form(&form[2..]), Some(roles));
        let mut errors = Vec::new();
        assert_eq!(Roles::from_json(&roles.json(), &mut errors), roles);
        assert!(errors.is_empty(), "{errors:?}");
        let mut nothing = String::new();
        Roles::new().form(&mut nothing);
        assert_eq!(nothing, "");
    }

    #[test]
    fn a_short_forms_roles_have_one_spelling() {
        for bad in [
            "",
            "a",
            "affffff0f141",
            "affffff0f1411x",
            "aFFFFFF0f1411",
            "bffffff0f1411affffff0f1411",
            "affffff0f1411affffff0f1411",
            "zffffff0f1411",
            "affffff0f141g",
        ] {
            assert_eq!(Roles::read_form(bad), None, "{bad:?}");
        }
        for bad in [
            "",
            "b",
            "ba",
            "baffffff0f141",
            "baffffff0f1411x",
            "baFFFFFF0f1411",
            "bbffffff0f1411baffffff0f1411",
            "baffffff0f1411baffffff0f1411",
            "bzffffff0f1411",
            "zzffffff0f1411",
        ] {
            let mut roles = Roles::new();
            assert_eq!(roles.read_parts_form(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_role_that_fails_contrast_is_named_in_light_and_in_dark() {
        // A pale card in light: secondary text and hints no longer read on it.
        let pale = Roles::new().card(Rgb::hex(0x9a9a9a), Rgb::hex(0x0f1411));
        let errors = pale.errors(Theme::NAVREE.spec());
        assert!(!errors.is_empty());
        assert!(errors.iter().all(|(at, _)| at == "card"), "{errors:?}");
        assert!(
            errors.iter().any(
                |(_, what)| what.starts_with("fg-3 on card is ") && what.contains(" in light;")
            ),
            "{errors:?}"
        );
        // A ghost text too dark to read in dark mode.
        let dim = Roles::new().ghost_text(Rgb::hex(0x0a0a0a), Rgb::hex(0x333333));
        let errors = dim.errors(Theme::NAVREE.spec());
        assert!(
            errors
                .iter()
                .any(|(at, what)| at == "ghost-fg" && what.contains(" in dark;")),
            "{errors:?}"
        );
        // A ghost button on a card: both roles at once.
        let both = Roles::new()
            .card(Rgb::hex(0xd0d0d0), Rgb::hex(0x0f1411))
            .ghost_text(Rgb::hex(0x6a6a6a), Rgb::hex(0xe9efeb));
        let errors = both.errors(Theme::NAVREE.spec());
        assert!(
            errors
                .iter()
                .any(|(_, what)| what.starts_with("ghost-fg on card ")),
            "{errors:?}"
        );
        // Muted text on the inverse surface that doesn't read.
        let murky = Roles::new().inverse(
            Inverse::new()
                .surface(Rgb::hex(0x0a0a0a), Rgb::hex(0xeaeae7))
                .muted(Rgb::hex(0x333333), Rgb::hex(0x3d3d3a)),
        );
        let errors = murky.errors(Theme::NAVREE.spec());
        assert!(
            errors.iter().any(|(at, what)| at == "inverse-fg-2"
                && what.starts_with("inverse-fg-2 on inverse is ")
                && what.contains(" in light, on the inverse surface;")),
            "{errors:?}"
        );
        assert!(
            errors.iter().all(|(at, _)| at.starts_with("inverse")),
            "named by the surface's parts: {errors:?}"
        );
    }

    #[test]
    fn the_stylesheet_reads_each_role_with_the_token_it_stands_for() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
        let mut css = String::new();
        for dir in [root.clone(), root.join("extra")] {
            for entry in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
                if entry.path().extension().is_some_and(|ext| ext == "css") {
                    css.push_str(&std::fs::read_to_string(entry.path()).unwrap());
                }
            }
        }
        for role in &TABLE[..INVERSE] {
            let read = format!("var(--{},", role.name);
            let reads: Vec<&str> = css
                .match_indices(&read)
                .map(|(at, _)| &css[at + read.len()..])
                .collect();
            assert!(!reads.is_empty(), "{} is read by no rule", role.name);
            for fallback in reads {
                let expected = if role.name == "nav-icon" {
                    "currentColor)".to_owned()
                } else {
                    format!("var(--{}))", role.stands_for.name())
                };
                assert!(
                    fallback.starts_with(&expected),
                    "{} falls back to {fallback:.20}, not {expected}",
                    role.name
                );
            }
        }
        // The inverse surface flips the scheme its parts read.
        assert!(css.contains(":where([data-inverse]){color-scheme:light;color:var(--fg-1)}"));
    }
}
