//! Status and category tones: [`Hue`], [`ToneColours`] and [`Tones`].
//!
//! Nine hues (`blue`, `cyan`, `green`, `yellow`, `orange`, `red`, `pink`, `purple` and `gray`)
//! each carry four optional colours in light and dark: a pill's `fill`, its `ink`, a `dot` for
//! badge and status dots, and `text` for toned text on the page. Four statuses (`info`, `success`,
//! `warning`, `danger`) point at a hue (`Blue`, `Green`, `Yellow`, `Red` by default) and `neutral`
//! defaults to none (an untoned badge); a theme can point any of them at another hue.
//!
//! Only what a theme sets is written into its stylesheet, as `--tone-<key>-*` properties, and each
//! colour set is measured in both palettes: `ink` on `fill` at 4.5:1, `text` on the page and cards
//! at 4.5:1, and `dot` on the page and cards at 3:1, with unset parts at their defaults.

use std::fmt::Write as _;

use serde_json::{Map, Value};

use super::fields::{Entry, ThemeFieldGroup, ThemeFieldKind};
use super::roles::{Pair, write_colour};
use super::{Palette, Rgb, Side, ThemeSpec, Token};

/// How many hues [`Tones`] carries.
const HUES: usize = 9;

/// How many colour slots each [`Hue`] holds (`fill`, `ink`, `dot`, `text`).
const SLOTS: usize = 4;

/// How many statuses [`Tones`] can redirect (`info`, `success`, `warning`, `danger`, `neutral`).
const STATUSES: usize = 5;

/// One of the nine hues in [`Tones`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Hue {
    /// Blue (`blue`, and `info` by default).
    Blue,
    /// Cyan (`cyan`).
    Cyan,
    /// Green (`green`, and `success` by default).
    Green,
    /// Yellow (`yellow`, and `warning` by default).
    Yellow,
    /// Orange (`orange`).
    Orange,
    /// Red (`red`, and `danger` by default).
    Red,
    /// Pink (`pink` and `rose`).
    Pink,
    /// Purple (`purple` and `violet`).
    Purple,
    /// Gray (`gray` and `slate`).
    Gray,
}

impl Hue {
    /// Every hue, in the order a sheet and short form write them.
    pub const ALL: [Self; HUES] = [
        Self::Blue,
        Self::Cyan,
        Self::Green,
        Self::Yellow,
        Self::Orange,
        Self::Red,
        Self::Pink,
        Self::Purple,
        Self::Gray,
    ];

    /// The hue's name in CSS (`--tone-<name>-*`) and stored JSON.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Cyan => "cyan",
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Orange => "orange",
            Self::Red => "red",
            Self::Pink => "pink",
            Self::Purple => "purple",
            Self::Gray => "gray",
        }
    }

    /// The hue called `name` (`blue`, `orange`, …), exactly.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|hue| hue.name() == name)
    }

    /// Its Rust variant name, for [`Theme::to_rust`](super::Theme::to_rust).
    const fn variant(self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Green => "Green",
            Self::Yellow => "Yellow",
            Self::Orange => "Orange",
            Self::Red => "Red",
            Self::Pink => "Pink",
            Self::Purple => "Purple",
            Self::Gray => "Gray",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }

    /// Its single-letter key in the `-o` short-form segment.
    const fn key(self) -> char {
        match self {
            Self::Blue => 'a',
            Self::Cyan => 'b',
            Self::Green => 'c',
            Self::Yellow => 'd',
            Self::Orange => 'e',
            Self::Red => 'f',
            Self::Pink => 'g',
            Self::Purple => 'h',
            Self::Gray => 'i',
        }
    }

    fn from_key(key: char) -> Option<Self> {
        Self::ALL.into_iter().find(|hue| hue.key() == key)
    }

    /// Today's base colour expression in CSS.
    pub(crate) const fn base_css(self) -> &'static str {
        match self {
            Self::Blue => "var(--info)",
            Self::Cyan => "var(--cyan)",
            Self::Green => "var(--success)",
            Self::Yellow => "var(--amber)",
            Self::Orange => "color-mix(in oklab,var(--amber) 60%,var(--danger))",
            Self::Red => "var(--danger)",
            Self::Pink => "var(--rose)",
            Self::Purple => "var(--violet)",
            Self::Gray => "var(--fg-3)",
        }
    }

    /// Today's base colour in `palette`.
    fn default_colour(self, palette: &Palette) -> Rgb {
        match self {
            Self::Blue => palette.get(Token::Info),
            Self::Cyan => palette.get(Token::Cyan),
            Self::Green => palette.get(Token::Success),
            Self::Yellow => palette.get(Token::Amber),
            Self::Orange => palette
                .get(Token::Amber)
                .mix(palette.get(Token::Danger), 0.4),
            Self::Red => palette.get(Token::Danger),
            Self::Pink => palette.get(Token::Rose),
            Self::Purple => palette.get(Token::Violet),
            Self::Gray => palette.get(Token::Fg3),
        }
    }
}

/// One colour slot of a hue: its JSON/Rust method name, CSS property suffix and short-form key.
struct Slot {
    /// Builder method and JSON key.
    method: &'static str,
    /// Suffix after `--tone-<key>-`.
    css: &'static str,
    /// Second letter of the entry's key in `-o`.
    key: char,
}

const SLOT_TABLE: [Slot; SLOTS] = [
    Slot {
        method: "fill",
        css: "fill",
        key: 'a',
    },
    Slot {
        method: "ink",
        css: "ink",
        key: 'b',
    },
    Slot {
        method: "dot",
        css: "dot",
        key: 'c',
    },
    Slot {
        method: "text",
        css: "fg",
        key: 'd',
    },
];

/// One status mapping: its name, default hue (if any), and short-form key under `'s'`.
struct Status {
    name: &'static str,
    default: Option<Hue>,
    key: char,
}

const STATUS_TABLE: [Status; STATUSES] = [
    Status {
        name: "info",
        default: Some(Hue::Blue),
        key: 'a',
    },
    Status {
        name: "success",
        default: Some(Hue::Green),
        key: 'b',
    },
    Status {
        name: "warning",
        default: Some(Hue::Yellow),
        key: 'c',
    },
    Status {
        name: "danger",
        default: Some(Hue::Red),
        key: 'd',
    },
    Status {
        name: "neutral",
        default: None,
        key: 'e',
    },
];

/// The four colours of one [`Hue`], each given for light mode then dark mode: a pill's
/// background (`fill`), its text (`ink`), a dot (`dot`), and toned text on the page (`text`).
/// A part you leave unset keeps the toolkit's default derived from the palette.
///
/// ```
/// use navree_ui::theme::{Rgb, ToneColours};
///
/// let blue = ToneColours::new()
///     .fill(Rgb::hex(0xeff6ff), Rgb::hex(0x172554))
///     .ink(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
///     .dot(Rgb::hex(0x2563eb), Rgb::hex(0x60a5fa))
///     .text(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd));
/// assert!(!blue.is_empty());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct ToneColours([Option<Pair>; SLOTS]);

impl ToneColours {
    /// Every part at the toolkit's default.
    pub const fn new() -> Self {
        Self([None; SLOTS])
    }

    const fn with(mut self, at: usize, light: Rgb, dark: Rgb) -> Self {
        self.0[at] = Some((light, dark));
        self
    }

    /// The background of a pill or badge in this hue.
    pub const fn fill(self, light: Rgb, dark: Rgb) -> Self {
        self.with(0, light, dark)
    }

    /// The text of a pill or badge in this hue.
    pub const fn ink(self, light: Rgb, dark: Rgb) -> Self {
        self.with(1, light, dark)
    }

    /// A dot or solid mark in this hue: a status dot or a badge's dot.
    pub const fn dot(self, light: Rgb, dark: Rgb) -> Self {
        self.with(2, light, dark)
    }

    /// Toned text drawn directly on the page or on a card (such as an overdue date).
    pub const fn text(self, light: Rgb, dark: Rgb) -> Self {
        self.with(3, light, dark)
    }

    /// Whether no colour is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// Status and category colours for badges, dots and toned text, carried by
/// [`Roles::tones`](super::Roles::tones).
///
/// Each [`Hue`] takes up to four colours ([`ToneColours`]), and each status (`info`, `success`,
/// `warning`, `danger`, `neutral`) can point at another hue.
///
/// ```
/// use navree_ui::theme::{Hue, Rgb, Roles, Theme, ThemeId, ToneColours, Tones};
///
/// let tones = Tones::new()
///     .hue(
///         Hue::Blue,
///         ToneColours::new()
///             .fill(Rgb::hex(0xeff6ff), Rgb::hex(0x172554))
///             .ink(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
///             .dot(Rgb::hex(0x2563eb), Rgb::hex(0x60a5fa))
///             .text(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd)),
///     )
///     .warning(Hue::Orange)
///     .neutral(Hue::Gray);
/// let theme = Theme::NAVREE
///     .renamed(ThemeId::parse("agra").unwrap(), "Agra")
///     .with_roles(Roles::new().tones(tones))
///     .unwrap();
/// assert!(theme.css().unwrap().contains("--tone-blue-fill:"));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct Tones {
    hues: [ToneColours; HUES],
    statuses: [Option<Hue>; STATUSES],
}

impl Tones {
    /// The longest `-o` short-form segment: `-o`, 9 hues × 4 colours × 14 bytes, and 5 statuses × 3 bytes.
    pub(crate) const FORM_MOST: usize = 2 + HUES * SLOTS * 14 + STATUSES * 3;

    /// Every hue and status at the toolkit's default.
    pub const fn new() -> Self {
        Self {
            hues: [ToneColours::new(); HUES],
            statuses: [None; STATUSES],
        }
    }

    /// Sets the colours for `hue`, replacing any set before.
    pub const fn hue(mut self, hue: Hue, colours: ToneColours) -> Self {
        self.hues[hue.index()] = colours;
        self
    }

    const fn status(mut self, at: usize, hue: Hue) -> Self {
        self.statuses[at] = match STATUS_TABLE[at].default {
            Some(default) if default as usize == hue as usize => None,
            _ => Some(hue),
        };
        self
    }

    /// Points the `info` status at `hue` (default: [`Hue::Blue`]).
    pub const fn info(self, hue: Hue) -> Self {
        self.status(0, hue)
    }

    /// Points the `success` status at `hue` (default: [`Hue::Green`]).
    pub const fn success(self, hue: Hue) -> Self {
        self.status(1, hue)
    }

    /// Points the `warning` status at `hue` (default: [`Hue::Yellow`]).
    pub const fn warning(self, hue: Hue) -> Self {
        self.status(2, hue)
    }

    /// Points the `danger` status at `hue` (default: [`Hue::Red`]).
    pub const fn danger(self, hue: Hue) -> Self {
        self.status(3, hue)
    }

    /// Points an untoned badge (`neutral`) at `hue` (default: none).
    pub const fn neutral(self, hue: Hue) -> Self {
        self.status(4, hue)
    }

    /// Whether no hue colour and no status mapping is set.
    pub fn is_empty(&self) -> bool {
        self.hues.iter().all(ToneColours::is_empty) && self.statuses.iter().all(Option::is_none)
    }

    /// Measures every tone colour that is set, in both palettes: `ink` on `fill` at 4.5:1,
    /// `text` on page and card at 4.5:1, and `dot` on page and card at 3:1, with unset parts at
    /// their defaults.
    pub(crate) fn errors(
        &self,
        spec: &ThemeSpec,
        card: Option<Pair>,
        out: &mut Vec<(String, String)>,
    ) {
        if self.is_empty() {
            return;
        }
        for side in Side::BOTH {
            let palette = spec.palette(side);
            let fg = palette.get(Token::Fg);
            let page = palette.get(Token::Ink0);
            let card_bg = card.map_or(palette.get(Token::Ink1), |pair| pick(pair, side));
            let card_name = if card.is_some() { "card" } else { "ink-1" };
            for hue in Hue::ALL {
                let colours = self.hues[hue.index()];
                if colours.is_empty() {
                    continue;
                }
                let h = hue.name();
                let base = hue.default_colour(palette);
                let fill = colours.0[0].map(|pair| pick(pair, side));
                let ink = colours.0[1].map(|pair| pick(pair, side));
                let dot = colours.0[2].map(|pair| pick(pair, side));
                let text = colours.0[3].map(|pair| pick(pair, side));
                // Pill: ink on fill at 4.5:1.
                match (ink, fill) {
                    (Some(ink), Some(fill)) => {
                        check_pair(
                            &format!("tone-{h}-ink"),
                            &format!("tone-{h}-ink"),
                            ink,
                            &format!("tone-{h}-fill"),
                            fill,
                            4.5,
                            side,
                            out,
                        );
                    }
                    (None, Some(fill)) => {
                        let default_ink = base.mix(fg, 0.22);
                        check_pair(
                            &format!("tone-{h}-fill"),
                            &format!("{h} 78% into fg"),
                            default_ink,
                            &format!("tone-{h}-fill"),
                            fill,
                            4.5,
                            side,
                            out,
                        );
                    }
                    (Some(ink), None) => {
                        check_pair(
                            &format!("tone-{h}-ink"),
                            &format!("tone-{h}-ink"),
                            ink,
                            &format!("{h} 13% over ink-0"),
                            base.over(page, 0.13),
                            4.5,
                            side,
                            out,
                        );
                        check_pair(
                            &format!("tone-{h}-ink"),
                            &format!("tone-{h}-ink"),
                            ink,
                            &format!("{h} 13% over {card_name}"),
                            base.over(card_bg, 0.13),
                            4.5,
                            side,
                            out,
                        );
                    }
                    (None, None) => {}
                }
                // Toned text on page and card at 4.5:1.
                if let Some(text) = text {
                    let name = format!("tone-{h}-fg");
                    check_pair(&name, &name, text, "ink-0", page, 4.5, side, out);
                    check_pair(&name, &name, text, card_name, card_bg, 4.5, side, out);
                }
                // Dot on page and card at 3:1.
                if let Some(dot) = dot {
                    let name = format!("tone-{h}-dot");
                    check_pair(&name, &name, dot, "ink-0", page, 3.0, side, out);
                    check_pair(&name, &name, dot, card_name, card_bg, 3.0, side, out);
                }
            }
        }
    }

    /// `;--tone-...` declarations for every tone colour and status mapping set.
    pub(crate) fn css(&self, out: &mut String) {
        if self.is_empty() {
            return;
        }
        for hue in Hue::ALL {
            let colours = self.hues[hue.index()];
            for (slot, value) in SLOT_TABLE.iter().zip(colours.0) {
                let Some(pair) = value else { continue };
                let _ = write!(out, ";--tone-{}-{}:", hue.name(), slot.css);
                write_colour(out, pair);
            }
        }
        for (at, status) in STATUS_TABLE.iter().enumerate() {
            if status.name == "neutral" {
                let Some(target) = self.statuses[at] else {
                    continue;
                };
                let colours = self.hues[target.index()];
                out.push_str(";--tone-neutral-fill:");
                match colours.0[0] {
                    Some(pair) => write_colour(out, pair),
                    None => {
                        let _ = write!(
                            out,
                            "color-mix(in oklab,{} 13%,transparent)",
                            target.base_css()
                        );
                    }
                }
                out.push_str(";--tone-neutral-ink:");
                match colours.0[1] {
                    Some(pair) => write_colour(out, pair),
                    None => {
                        let _ = write!(
                            out,
                            "color-mix(in oklab,{} 78%,var(--fg))",
                            target.base_css()
                        );
                    }
                }
                continue;
            }
            let target = self.statuses[at].or(status.default);
            if let Some(redirect) = self.statuses[at] {
                let _ = write!(out, ";--tone-{}:{}", status.name, redirect.base_css());
            }
            if let Some(target) = target {
                let colours = self.hues[target.index()];
                for (slot, value) in SLOT_TABLE.iter().zip(colours.0) {
                    let Some(pair) = value else { continue };
                    let _ = write!(out, ";--tone-{}-{}:", status.name, slot.css);
                    write_colour(out, pair);
                }
            }
        }
    }

    /// The custom properties written by [`css`](Self::css), without `--`, for nested theme resets.
    pub(crate) fn names(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.is_empty() {
            return out;
        }
        for hue in Hue::ALL {
            let colours = self.hues[hue.index()];
            for (slot, value) in SLOT_TABLE.iter().zip(colours.0) {
                if value.is_some() {
                    out.push(format!("tone-{}-{}", hue.name(), slot.css));
                }
            }
        }
        for (at, status) in STATUS_TABLE.iter().enumerate() {
            if status.name == "neutral" {
                if self.statuses[at].is_some() {
                    out.push("tone-neutral-fill".to_owned());
                    out.push("tone-neutral-ink".to_owned());
                }
                continue;
            }
            let target = self.statuses[at].or(status.default);
            if self.statuses[at].is_some() {
                out.push(format!("tone-{}", status.name));
            }
            if let Some(target) = target {
                let colours = self.hues[target.index()];
                for (slot, value) in SLOT_TABLE.iter().zip(colours.0) {
                    if value.is_some() {
                        out.push(format!("tone-{}-{}", status.name, slot.css));
                    }
                }
            }
        }
        out
    }

    /// Its part of the short form: `-o`, hue colours (`<hue a..i><slot a..d><12 hex>`), then
    /// status redirects (`s<status a..e><hue a..i>`). Nothing when empty.
    pub(crate) fn form(&self, out: &mut String) {
        if self.is_empty() {
            return;
        }
        out.push_str("-o");
        for hue in Hue::ALL {
            let colours = self.hues[hue.index()];
            for (slot, value) in SLOT_TABLE.iter().zip(colours.0) {
                let Some((light, dark)) = value else {
                    continue;
                };
                out.push(hue.key());
                out.push(slot.key);
                light.write_digits(out);
                dark.write_digits(out);
            }
        }
        for (status, target) in STATUS_TABLE.iter().zip(self.statuses) {
            let Some(hue) = target else { continue };
            out.push('s');
            out.push(status.key);
            out.push(hue.key());
        }
    }

    /// Reads the short form's tones (the text after `-o`). `None` for anything not in canonical
    /// order or with unknown keys.
    pub(crate) fn read_form(text: &str) -> Option<Self> {
        if text.is_empty() {
            return None;
        }
        let mut tones = Self::new();
        let mut rest = text;
        let mut last_hue_slot: Option<(char, char)> = None;
        let mut last_status: Option<char> = None;
        while let Some(first) = rest.chars().next() {
            if first == 's' {
                let mut chars = rest[1..].chars();
                let status_key = chars.next()?;
                let hue_key = chars.next()?;
                if last_status.is_some_and(|last| status_key <= last) {
                    return None;
                }
                last_status = Some(status_key);
                let at = STATUS_TABLE
                    .iter()
                    .position(|status| status.key == status_key)?;
                let hue = Hue::from_key(hue_key)?;
                if STATUS_TABLE[at].default == Some(hue) {
                    return None;
                }
                tones.statuses[at] = Some(hue);
                rest = &rest[3..];
            } else {
                if last_status.is_some() {
                    return None;
                }
                let hue = Hue::from_key(first)?;
                let slot_key = rest[1..].chars().next()?;
                let pair_key = (first, slot_key);
                if last_hue_slot.is_some_and(|last| pair_key <= last) {
                    return None;
                }
                last_hue_slot = Some(pair_key);
                let slot = SLOT_TABLE.iter().position(|slot| slot.key == slot_key)?;
                let digits = rest.get(2..14)?;
                if !digits
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                {
                    return None;
                }
                let read = |from: usize| u32::from_str_radix(&digits[from..from + 6], 16).ok();
                tones.hues[hue.index()].0[slot] = Some((Rgb::hex(read(0)?), Rgb::hex(read(6)?)));
                rest = &rest[14..];
            }
        }
        Some(tones)
    }

    /// Its stored form: hues as objects of colour pairs, statuses as hue names.
    pub(crate) fn json(&self) -> Value {
        let mut map = Map::new();
        for hue in Hue::ALL {
            let colours = self.hues[hue.index()];
            if colours.is_empty() {
                continue;
            }
            let mut inner = Map::new();
            for (slot, value) in SLOT_TABLE.iter().zip(colours.0) {
                let Some((light, dark)) = value else {
                    continue;
                };
                let mut pair = Map::new();
                pair.insert("light".to_owned(), Value::String(light.to_hex()));
                pair.insert("dark".to_owned(), Value::String(dark.to_hex()));
                inner.insert(slot.method.to_owned(), Value::Object(pair));
            }
            map.insert(hue.name().to_owned(), Value::Object(inner));
        }
        for (status, target) in STATUS_TABLE.iter().zip(self.statuses) {
            let Some(hue) = target else { continue };
            map.insert(status.name.to_owned(), Value::String(hue.name().to_owned()));
        }
        Value::Object(map)
    }

    /// Every field of stored tones, under `at`, in the order [`json`](Self::json) writes them:
    /// each colour of each hue by [`Hue::ALL`] and [`SLOT_TABLE`], then the statuses by
    /// [`STATUS_TABLE`].
    pub(crate) fn field_entries(at: &str, out: &mut Vec<Entry>) {
        for hue in Hue::ALL {
            for slot in &SLOT_TABLE {
                out.push((
                    ThemeFieldGroup::Tone,
                    format!("{at}.{}.{}", hue.name(), slot.method),
                    ThemeFieldKind::ColourPair,
                ));
            }
        }
        for status in &STATUS_TABLE {
            out.push((
                ThemeFieldGroup::Tone,
                format!("{at}.{}", status.name),
                ThemeFieldKind::Hue,
            ));
        }
    }

    /// Reads stored tones, naming each bad field under `roles.tones.`.
    pub(crate) fn from_json(value: &Value, errors: &mut Vec<(String, String)>) -> Self {
        let mut tones = Self::new();
        let Value::Object(map) = value else {
            errors.push((
                "roles.tones".to_owned(),
                "Give hues with their colours and statuses pointing at a hue.".to_owned(),
            ));
            return tones;
        };
        for (name, value) in map {
            let at = format!("roles.tones.{}", super::codec::clip(name));
            if let Some(hue) = Hue::from_name(name) {
                let Value::Object(slots) = value else {
                    errors.push((at, "Give fill, ink, dot or text colours.".to_owned()));
                    continue;
                };
                for (slot_name, slot_value) in slots {
                    let slot_at = format!("{at}.{}", super::codec::clip(slot_name));
                    let Some(slot_index) =
                        SLOT_TABLE.iter().position(|slot| slot.method == slot_name)
                    else {
                        errors.push((slot_at, "Use fill, ink, dot or text.".to_owned()));
                        continue;
                    };
                    if let Some(pair) = read_json_pair(slot_value, &slot_at, errors) {
                        tones.hues[hue.index()].0[slot_index] = Some(pair);
                    }
                }
            } else if let Some(status_index) =
                STATUS_TABLE.iter().position(|status| status.name == name)
            {
                match value.as_str().and_then(Hue::from_name) {
                    Some(hue) => tones = tones.status(status_index, hue),
                    None => errors.push((at, ThemeFieldKind::Hue.rule())),
                }
            } else {
                errors.push((at, "This is not a hue or a status.".to_owned()));
            }
        }
        tones
    }

    /// The tones as Rust: `Tones::new()` and a call for each hue and status set.
    pub(crate) fn rust(&self) -> String {
        let mut out = String::from("Tones::new()");
        for hue in Hue::ALL {
            let colours = self.hues[hue.index()];
            if colours.is_empty() {
                continue;
            }
            let _ = write!(
                out,
                "\n            .hue(\n                Hue::{},\n                ToneColours::new()",
                hue.variant()
            );
            for (slot, value) in SLOT_TABLE.iter().zip(colours.0) {
                let Some((light, dark)) = value else {
                    continue;
                };
                let _ = write!(
                    out,
                    "\n                    .{}(rgb(0x{:06x}), rgb(0x{:06x}))",
                    slot.method,
                    light.to_u32(),
                    dark.to_u32()
                );
            }
            out.push_str(",\n            )");
        }
        for (status, target) in STATUS_TABLE.iter().zip(self.statuses) {
            let Some(hue) = target else { continue };
            let _ = write!(
                out,
                "\n            .{}(Hue::{})",
                status.name,
                hue.variant()
            );
        }
        out
    }

    /// The names a Rust export of these tones uses from the theme module.
    pub(crate) fn rust_names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self.is_empty() {
            return names;
        }
        names.push("Hue");
        if self.hues.iter().any(|colours| !colours.is_empty()) {
            names.push("ToneColours");
        }
        names.push("Tones");
        names
    }
}

/// Reads `{ "light": "#...", "dark": "#..." }`, pushing any errors under `at`.
pub(crate) fn read_json_pair(
    value: &Value,
    at: &str,
    errors: &mut Vec<(String, String)>,
) -> Option<Pair> {
    let Value::Object(pair) = value else {
        errors.push((at.to_owned(), ThemeFieldKind::ColourPair.rule()));
        return None;
    };
    if let Some(key) = pair
        .keys()
        .find(|key| !matches!(key.as_str(), "light" | "dark"))
    {
        errors.push((
            format!("{at}.{}", super::codec::clip(key)),
            "This field is not part of a role.".to_owned(),
        ));
        return None;
    }
    let read = |side: &str| match pair.get(side).and_then(Value::as_str) {
        Some(text) => Rgb::parse(text).map_err(|why| why.to_string()),
        None => Err("Missing.".to_owned()),
    };
    match (read("light"), read("dark")) {
        (Ok(light), Ok(dark)) => Some((light, dark)),
        (light, dark) => {
            if let Err(why) = light {
                errors.push((format!("{at}.light"), why));
            }
            if let Err(why) = dark {
                errors.push((format!("{at}.dark"), why));
            }
            None
        }
    }
}

const fn pick(pair: Pair, side: Side) -> Rgb {
    match side {
        Side::Light => pair.0,
        Side::Dark => pair.1,
    }
}

#[allow(clippy::too_many_arguments)]
fn check_pair(
    at: &str,
    text_name: &str,
    text: Rgb,
    on_name: &str,
    on: Rgb,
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
    if !out.iter().any(|(a, w)| a == at && *w == what) {
        out.push((at.to_owned(), what));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    fn sample_colours() -> ToneColours {
        ToneColours::new()
            .fill(Rgb::hex(0xeff6ff), Rgb::hex(0x172554))
            .ink(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
            .dot(Rgb::hex(0x2563eb), Rgb::hex(0x60a5fa))
            .text(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
    }

    #[test]
    fn fields_lists_each_colour_of_each_hue_and_each_status() {
        let tones = crate::theme::fields()
            .iter()
            .filter(|field| field.group == ThemeFieldGroup::Tone)
            .count();
        assert_eq!(tones, HUES * SLOTS + STATUSES);
    }

    #[test]
    fn tones_round_trip_short_form_json_and_rust() {
        let tones = Tones::new()
            .hue(Hue::Blue, sample_colours())
            .hue(Hue::Orange, sample_colours())
            .warning(Hue::Orange)
            .neutral(Hue::Gray);
        let mut form = String::new();
        tones.form(&mut form);
        assert!(form.starts_with("-oaa"), "{form}");
        assert_eq!(Tones::read_form(&form[2..]), Some(tones));
        let mut errors = Vec::new();
        assert_eq!(Tones::from_json(&tones.json(), &mut errors), tones);
        assert!(errors.is_empty(), "{errors:?}");
        let rust = tones.rust();
        assert!(rust.contains("Hue::Blue"), "{rust}");
        assert!(rust.contains(".warning(Hue::Orange)"), "{rust}");
        assert!(rust.contains(".neutral(Hue::Gray)"), "{rust}");
        assert_eq!(tones.rust_names(), ["Hue", "ToneColours", "Tones"]);
    }

    #[test]
    fn tones_short_form_has_one_spelling() {
        for bad in [
            "",
            "a",
            "aa000000",
            "ae000000000000",
            "za000000000000",
            "aa000000000000aa000000000000",
            "ba000000000000aa000000000000",
            "saa", // info -> Blue is the default
            "scd", // warning -> Yellow is the default
            "szz",
            "sbaaa000000000000", // hue after status
            "sbsa",
        ] {
            assert_eq!(Tones::read_form(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn tones_css_writes_hue_and_status_properties() {
        let tones = Tones::new()
            .hue(Hue::Blue, sample_colours())
            .hue(Hue::Orange, sample_colours())
            .warning(Hue::Orange)
            .neutral(Hue::Blue);
        let mut css = String::new();
        tones.css(&mut css);
        for expected in [
            ";--tone-blue-fill:light-dark(#eff6ff,#172554)",
            ";--tone-blue-ink:light-dark(#1d4ed8,#93c5fd)",
            ";--tone-blue-dot:light-dark(#2563eb,#60a5fa)",
            ";--tone-blue-fg:light-dark(#1d4ed8,#93c5fd)",
            ";--tone-info-fill:light-dark(#eff6ff,#172554)",
            ";--tone-warning:color-mix(in oklab,var(--amber) 60%,var(--danger))",
            ";--tone-warning-fill:light-dark(#eff6ff,#172554)",
            ";--tone-neutral-fill:light-dark(#eff6ff,#172554)",
            ";--tone-neutral-ink:light-dark(#1d4ed8,#93c5fd)",
        ] {
            assert!(css.contains(expected), "{expected} in {css}");
        }
        // Every property written by `css()` is listed in `names()`.
        for name in tones.names() {
            assert!(css.contains(&format!(";--{name}:")), "{name} in {css}");
        }
    }

    #[test]
    fn tones_measure_ink_text_and_dot_and_refuse_failing_ones() {
        let mut errors = Vec::new();
        Tones::new().hue(Hue::Blue, sample_colours()).errors(
            Theme::NAVREE.spec(),
            None,
            &mut errors,
        );
        assert!(errors.is_empty(), "{errors:?}");

        // Pale ink on pale fill fails 4.5:1.
        let mut bad_ink = Vec::new();
        Tones::new()
            .hue(
                Hue::Blue,
                ToneColours::new()
                    .fill(Rgb::hex(0xeff6ff), Rgb::hex(0x172554))
                    .ink(Rgb::hex(0xcbd5e1), Rgb::hex(0x93c5fd)),
            )
            .errors(Theme::NAVREE.spec(), None, &mut bad_ink);
        assert!(
            bad_ink
                .iter()
                .any(|(at, what)| at == "tone-blue-ink" && what.contains(" in light;")),
            "{bad_ink:?}"
        );

        // Pale dot on white fails 3:1.
        let mut bad_dot = Vec::new();
        Tones::new()
            .hue(
                Hue::Green,
                ToneColours::new().dot(Rgb::hex(0xd0d0d0), Rgb::hex(0x60a5fa)),
            )
            .errors(Theme::NAVREE.spec(), None, &mut bad_dot);
        assert!(
            bad_dot
                .iter()
                .any(|(at, what)| at == "tone-green-dot" && what.contains("3:1")),
            "{bad_dot:?}"
        );

        // Pale text on white fails 4.5:1.
        let mut bad_text = Vec::new();
        Tones::new()
            .hue(
                Hue::Red,
                ToneColours::new().text(Rgb::hex(0xaaaaaa), Rgb::hex(0xfca5a5)),
            )
            .errors(Theme::NAVREE.spec(), None, &mut bad_text);
        assert!(
            bad_text
                .iter()
                .any(|(at, what)| at == "tone-red-fg" && what.contains("4.5:1")),
            "{bad_text:?}"
        );
    }

    #[test]
    fn full_tones_short_form_is_exactly_form_most() {
        let mut tones = Tones::new();
        for hue in Hue::ALL {
            tones = tones.hue(hue, sample_colours());
        }
        tones = tones
            .info(Hue::Cyan)
            .success(Hue::Blue)
            .warning(Hue::Orange)
            .danger(Hue::Pink)
            .neutral(Hue::Gray);
        let mut form = String::new();
        tones.form(&mut form);
        assert_eq!(form.len(), Tones::FORM_MOST, "{form}");
        assert_eq!(Tones::read_form(&form[2..]), Some(tones));
    }
}
