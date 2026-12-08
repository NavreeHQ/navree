//! A theme written down three ways, each read back by a strict parser:
//!
//! - the **short form**, `v1-0406-d-g-<dark>-<light>`, only `[0-9a-z-]`: the
//!   theme's stylesheet URL and what a cookie carries. A theme that says more than
//!   its spec adds a segment for each group of what it says (`-c` and the corners
//!   of each part, `-r` and its colour roles); one that doesn't keeps the form it
//!   always had;
//! - the **stored theme**, JSON with a schema name, for a database column or a
//!   file to share;
//! - **Rust**, a function returning the [`Theme`], to paste into an app.

use std::fmt::Write as _;

use serde_json::{Map, Value};

use super::fields::{Entry, ThemeFieldGroup, ThemeFieldKind};
use super::{
    Density, Extras, Font, LengthError, Palette, Radius, Rgb, Roles, Shape, Shortfall, Side,
    TOKEN_COUNT, Theme, ThemeSpec, Token,
};

/// A theme's id: `[a-z][a-z0-9-]*`, at most 32 characters, no `--` and no
/// trailing `-`. The built-in themes' ids are taken.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThemeId(String);

impl ThemeId {
    /// The longest id.
    pub const MAX: usize = 32;

    /// Reads an id.
    pub fn parse(text: &str) -> Result<Self, String> {
        let bytes = text.as_bytes();
        let shaped = !bytes.is_empty()
            && bytes.len() <= Self::MAX
            && bytes[0].is_ascii_lowercase()
            && bytes
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
            && !text.ends_with('-')
            && !text.contains("--");
        if !shaped {
            return Err(ThemeFieldKind::Id.rule());
        }
        if text == "custom" || Theme::builtin(text).is_some() {
            return Err("That id belongs to a built-in theme.".to_owned());
        }
        Ok(Self(text.to_owned()))
    }

    /// The id of a theme read from its values alone.
    pub(crate) fn custom() -> Self {
        Self("custom".to_owned())
    }

    /// The id.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ThemeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a stored theme was refused.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ImportError {
    /// The text is not a stored theme: each entry is where and what.
    Fields(Vec<(String, String)>),
    /// It reads, but text fails WCAG AA in these pairs.
    Contrast(Vec<Shortfall>),
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fields(fields) => {
                let mut first = true;
                for (at, what) in fields {
                    if !first {
                        f.write_str("; ")?;
                    }
                    first = false;
                    write!(f, "{at}: {what}")?;
                }
                Ok(())
            }
            Self::Contrast(list) => {
                write!(f, "{} pairs fall short of WCAG AA", list.len())
            }
        }
    }
}

impl std::error::Error for ImportError {}

/// The schema a stored theme names.
pub const SCHEMA: &str = "navree-theme/1";

/// The most text [`Theme::from_json`] reads. A theme that sets every value writes under two thirds
/// of it, so a stored theme with more space in it still reads.
pub const JSON_MOST: usize = 64 * 1024;

/// What a key at the top of a stored theme holds.
#[derive(Clone, Copy)]
enum Holds {
    /// A value of its own.
    Value(ThemeFieldKind),
    /// The two corners of the [`Radius`], by [`CORNERS`].
    Corners,
    /// A colour for each [`Token`].
    Palette,
    /// The [`Shape`]'s values, shadows and looks.
    Shape,
    /// The [`Roles`] and their tones.
    Roles,
}

/// Every key at the top of a stored theme, in the order [`Theme::to_json`] writes them, with
/// what each holds. [`Theme::from_json`] refuses any other, and
/// [`fields`](super::fields) lists what each holds.
const TOP: [(&str, Holds); 10] = [
    ("schema", Holds::Value(ThemeFieldKind::Schema)),
    ("id", Holds::Value(ThemeFieldKind::Id)),
    ("name", Holds::Value(ThemeFieldKind::Name)),
    ("radius", Holds::Corners),
    ("density", Holds::Value(ThemeFieldKind::Density)),
    ("font", Holds::Value(ThemeFieldKind::Font)),
    ("dark", Holds::Palette),
    ("light", Holds::Palette),
    ("shape", Holds::Shape),
    ("roles", Holds::Roles),
];

/// The keys of the radius: its controls' corner, then its surfaces'.
const CORNERS: [&str; 2] = ["control", "surface"];

/// Every field of a stored theme, by [`TOP`] and the tables of what its keys hold.
pub(crate) fn field_entries(out: &mut Vec<Entry>) {
    for (key, holds) in TOP {
        match holds {
            Holds::Value(kind) => out.push((ThemeFieldGroup::Top, key.to_owned(), kind)),
            Holds::Corners => {
                for corner in CORNERS {
                    out.push((
                        ThemeFieldGroup::Top,
                        format!("{key}.{corner}"),
                        ThemeFieldKind::Radius,
                    ));
                }
            }
            Holds::Palette => {
                for token in Token::ALL {
                    out.push((
                        ThemeFieldGroup::Palette,
                        format!("{key}.{}", token.name()),
                        ThemeFieldKind::Colour,
                    ));
                }
            }
            Holds::Shape => Shape::field_entries(key, out),
            Holds::Roles => Roles::field_entries(key, out),
        }
    }
}

const PALETTE_DIGITS: usize = TOKEN_COUNT * 6;

/// The length of the short form of a theme that says nothing beyond its spec.
pub(crate) const FORM_LEN: usize =
    2 + 1 + 4 + 1 + 1 + 1 + 1 + 1 + PALETTE_DIGITS + 1 + PALETTE_DIGITS;

/// The exact length of the longest short form a theme can have: the spec's plus every segment's
/// maximum. Held equal to the every-knob fixture by a test, so no buildable theme is refused.
pub(crate) const FORM_MOST: usize = FORM_LEN
    + Shape::FORM_MOST
    + Roles::PLAIN_FORM_MOST
    + Roles::PARTS_FORM_MOST
    + super::Tones::FORM_MOST;

const fn density_char(density: Density) -> char {
    match density {
        Density::Compact => 'c',
        Density::Default => 'd',
        Density::Comfortable => 'l',
    }
}

const fn font_char(font: Font) -> char {
    match font {
        Font::Geist => 'g',
        Font::System => 's',
        Font::Humanist => 'h',
        Font::Geometric => 'm',
        Font::Serif => 'r',
    }
}

/// The short form of `spec` and what the theme says beyond it: the spec's form, then a
/// segment for each group of what it says.
pub(crate) fn to_form_with(spec: &ThemeSpec, extras: &Extras) -> String {
    let mut out = to_form(spec);
    extras.shape.form(&mut out);
    extras.roles.form(&mut out);
    out
}

/// The short form of `spec` alone.
pub(crate) fn to_form(spec: &ThemeSpec) -> String {
    let mut out = String::with_capacity(FORM_LEN);
    let _ = write!(
        out,
        "v1-{:02}{:02}-{}-{}-",
        spec.radius.control(),
        spec.radius.surface(),
        density_char(spec.density),
        font_char(spec.font)
    );
    for (_, colour) in spec.dark.iter() {
        colour.write_digits(&mut out);
    }
    out.push('-');
    for (_, colour) in spec.light.iter() {
        colour.write_digits(&mut out);
    }
    out
}

/// The spec a short form holds, and what it says beyond: `None` for anything that isn't
/// exactly one, in its one canonical spelling.
pub(crate) fn from_form_with(form: &str) -> Option<(ThemeSpec, Extras)> {
    if form.len() > FORM_MOST || form.len() < FORM_LEN || !form.is_ascii() {
        return None;
    }
    let (base, more) = form.split_at(FORM_LEN);
    let spec = from_form(base)?;
    if more.is_empty() {
        return Some((spec, Extras::NONE));
    }
    let mut extras = Extras::NONE;
    let mut groups = more.strip_prefix('-')?.split('-');
    let mut shape = Shape::new();
    for group in groups.by_ref() {
        let tag = group.chars().next()?;
        if tag == 'r' {
            extras.roles.read_plain_form(&group[1..])?;
        } else if tag == 'p' {
            extras.roles.read_parts_form(&group[1..])?;
        } else if tag == 'o' {
            extras.roles.read_tones_form(&group[1..])?;
        } else if Shape::has_group(tag) {
            shape.read_group(tag, &group[1..])?;
        } else {
            return None;
        }
    }
    extras.shape = shape;
    // One spelling: groups in their order, each once, written as the theme writes them.
    (to_form_with(&spec, &extras) == form).then_some((spec, extras))
}

/// The spec a short form of a theme that says nothing beyond it holds: `None` for anything
/// that isn't exactly one, in its one canonical spelling.
pub(crate) fn from_form(form: &str) -> Option<ThemeSpec> {
    if form.len() != FORM_LEN || !form.is_ascii() {
        return None;
    }
    let mut parts = form.split('-');
    let (version, corners, density, font, dark, light) = (
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next()?,
    );
    if parts.next().is_some() || version != "v1" || corners.len() != 4 {
        return None;
    }
    if !corners.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let radius = Radius::new(corners[..2].parse().ok()?, corners[2..].parse().ok()?).ok()?;
    let density = Density::ALL
        .into_iter()
        .find(|d| density.len() == 1 && density.starts_with(density_char(*d)))?;
    let font = Font::ALL
        .into_iter()
        .find(|f| font.len() == 1 && font.starts_with(font_char(*f)))?;
    Some(ThemeSpec {
        dark: palette_from_digits(dark)?,
        light: palette_from_digits(light)?,
        radius,
        density,
        font,
    })
}

fn palette_from_digits(digits: &str) -> Option<Palette> {
    if digits.len() != PALETTE_DIGITS
        || !digits
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let mut colours = [Rgb::BLACK; TOKEN_COUNT];
    for (at, colour) in colours.iter_mut().enumerate() {
        let value = u32::from_str_radix(digits.get(at * 6..at * 6 + 6)?, 16).ok()?;
        *colour = Rgb::hex(value);
    }
    Some(Palette::from_array(colours))
}

impl Theme {
    /// The stored theme: JSON naming its schema, with every colour of both
    /// palettes. [`Theme::from_json`] reads it back.
    pub fn to_json(&self) -> String {
        let spec = self.spec();
        let palette = |palette: &Palette| {
            let mut map = Map::new();
            for (token, colour) in palette.iter() {
                map.insert(token.name().to_owned(), Value::String(colour.to_hex()));
            }
            Value::Object(map)
        };
        let mut radius = Map::new();
        radius.insert(
            CORNERS[0].to_owned(),
            Value::String(format!("{}px", spec.radius.control())),
        );
        radius.insert(
            CORNERS[1].to_owned(),
            Value::String(format!("{}px", spec.radius.surface())),
        );
        let mut root = Map::new();
        root.insert("schema".to_owned(), Value::String(SCHEMA.to_owned()));
        root.insert("id".to_owned(), Value::String(self.id().to_owned()));
        root.insert("name".to_owned(), Value::String(self.name().to_owned()));
        root.insert("radius".to_owned(), Value::Object(radius));
        root.insert(
            "density".to_owned(),
            Value::String(spec.density.id().to_owned()),
        );
        root.insert("font".to_owned(), Value::String(spec.font.id().to_owned()));
        root.insert("dark".to_owned(), palette(&spec.dark));
        root.insert("light".to_owned(), palette(&spec.light));
        let extras = self.extras();
        if !extras.shape.is_default() {
            root.insert("shape".to_owned(), extras.shape.json());
        }
        if !extras.roles.is_default() {
            root.insert("roles".to_owned(), extras.roles.json());
        }
        serde_json::to_string_pretty(&Value::Object(root)).unwrap_or_default()
    }

    /// Reads a stored theme. Every field is checked: the schema, an id, a name,
    /// the corners in px, a density and a font from the lists, a colour for
    /// every token of both palettes, each through [`Rgb::parse`], and the
    /// [`Shape`]'s values and the [`Roles`]' colours when it has them, each in
    /// range. Unknown fields are refused, so a misspelt one isn't lost. Then the
    /// contrast is checked, the roles' too.
    pub fn from_json(text: &str) -> Result<Self, ImportError> {
        if text.len() > JSON_MOST {
            return Err(fields("theme", "This file is larger than a theme."));
        }
        let value: Value =
            serde_json::from_str(text).map_err(|_| fields("theme", "This is not JSON."))?;
        let Value::Object(root) = value else {
            return Err(fields("theme", "A theme is a JSON object."));
        };
        let mut errors: Vec<(String, String)> = Vec::new();
        // What is missing comes after what is wrong, so a short list shows the worst first.
        let mut missing: Vec<(String, String)> = Vec::new();
        let mut error = |at: &str, what: &str| errors.push((at.to_owned(), what.to_owned()));
        for key in root.keys() {
            if !TOP.iter().any(|(top, _)| *top == key.as_str()) {
                error(&clip(key), "This field is not part of a theme.");
            }
        }
        let text_of = |key: &str| root.get(key).and_then(Value::as_str);
        if text_of("schema") != Some(SCHEMA) {
            error("schema", &ThemeFieldKind::Schema.rule());
        }
        let id = match text_of("id").map(ThemeId::parse) {
            Some(Ok(id)) => Some(id),
            Some(Err(why)) => {
                error("id", &why);
                None
            }
            None => {
                error("id", "Missing.");
                None
            }
        };
        let name = match text_of("name").map(|name| (clean_text(name, usize::MAX), name)) {
            Some((_, name)) if name.chars().any(reorders) => {
                error("name", "A name can't hold characters that reorder text.");
                None
            }
            Some((name, _)) if !name.is_empty() && name.chars().count() <= 64 => Some(name),
            Some(_) => {
                error("name", &ThemeFieldKind::Name.rule());
                None
            }
            None => {
                error("name", "Missing.");
                None
            }
        };
        let radius = match root.get("radius") {
            Some(Value::Object(corners)) => {
                let length = |key: &str| -> Result<u8, LengthError> {
                    corners
                        .get(key)
                        .and_then(Value::as_str)
                        .ok_or(LengthError::Format)
                        .and_then(Radius::parse)
                };
                let extra = corners.keys().find(|key| !CORNERS.contains(&key.as_str()));
                match (length(CORNERS[0]), length(CORNERS[1]), extra) {
                    (_, _, Some(key)) => {
                        error(
                            &format!("radius.{}", clip(key)),
                            "This field is not part of a theme.",
                        );
                        None
                    }
                    (Ok(control), Ok(surface), None) => match Radius::new(control, surface) {
                        Ok(radius) => Some(radius),
                        Err(why) => {
                            error("radius", &why.to_string());
                            None
                        }
                    },
                    (control, surface, None) => {
                        for (corner, length) in CORNERS.into_iter().zip([control, surface]) {
                            if let Err(why) = length {
                                error(&format!("radius.{corner}"), &why.to_string());
                            }
                        }
                        None
                    }
                }
            }
            _ => {
                error(
                    "radius",
                    "Give control and surface corners, such as \"4px\".",
                );
                None
            }
        };
        let density = text_of("density").and_then(Density::from_id);
        if density.is_none() {
            error("density", &ThemeFieldKind::Density.rule());
        }
        let font = text_of("font").and_then(Font::from_id);
        if font.is_none() {
            error("font", &ThemeFieldKind::Font.rule());
        }
        let mut palettes = [Palette::from_array([Rgb::BLACK; TOKEN_COUNT]); 2];
        for (side, palette) in Side::BOTH.into_iter().zip(palettes.iter_mut()) {
            let Some(Value::Object(colours)) = root.get(side.as_str()) else {
                error(side.as_str(), "Give a colour for every token.");
                continue;
            };
            for key in colours.keys() {
                if Token::from_name(key).is_none() {
                    error(
                        &format!("{}.{}", side.as_str(), clip(key)),
                        "This is not a token.",
                    );
                }
            }
            for token in Token::ALL {
                let at = format!("{}.{}", side.as_str(), token.name());
                match colours.get(token.name()).and_then(Value::as_str) {
                    Some(text) => match Rgb::parse(text) {
                        Ok(colour) => palette.set(token, colour),
                        Err(why) => error(&at, &why.to_string()),
                    },
                    None => missing.push((at, "Missing.".to_owned())),
                }
            }
        }
        let shape = root
            .get("shape")
            .map_or_else(Shape::new, |value| Shape::from_json(value, &mut errors));
        let roles = root
            .get("roles")
            .map_or_else(Roles::new, |value| Roles::from_json(value, &mut errors));
        errors.append(&mut missing);
        if !errors.is_empty() {
            return Err(ImportError::Fields(errors));
        }
        let (Some(id), Some(name), Some(radius), Some(density), Some(font)) =
            (id, name, radius, density, font)
        else {
            return Err(fields("theme", "This is not a theme."));
        };
        let [light, dark] = palettes;
        Self::custom(
            id,
            name,
            ThemeSpec {
                dark,
                light,
                radius,
                density,
                font,
            },
        )?
        .with_shape(shape)?
        .with_roles(roles)
    }

    /// The theme as Rust: a function returning it, for an app's code. `path` is
    /// where the toolkit is, `navree::ui` in an app.
    pub fn to_rust(&self, path: &str) -> String {
        let spec = self.spec();
        // `_theme` keeps a keyword id (`type`, `match`) from naming the function.
        let function = format!("{}_theme", self.id().replace('-', "_"));
        let extras = self.extras();
        let mut out = String::with_capacity(4096);
        let mut names = vec![
            "Density",
            "Font",
            "Palette",
            "Radius",
            "Rgb",
            "Theme",
            "ThemeId",
            "ThemeSpec",
        ];
        names.extend(extras.shape.rust_names());
        names.extend(extras.roles.rust_names());
        names.sort_unstable();
        let _ = writeln!(out, "use {path}::theme::{{{}}};\n", names.join(", "));
        let name = self.name().replace('\\', "\\\\").replace('"', "\\\"");
        let _ = writeln!(out, "/// The \"{}\" theme.", name.replace('\n', " "));
        let _ = writeln!(out, "pub fn {function}() -> Theme {{");
        out.push_str("    let rgb = Rgb::hex;\n    let spec = ThemeSpec {\n");
        for (side, palette) in [("dark", &spec.dark), ("light", &spec.light)] {
            let _ = writeln!(out, "        {side}: Palette::from_array([");
            for (token, colour) in palette.iter() {
                let _ = writeln!(
                    out,
                    "            rgb(0x{:06x}), // {}",
                    colour.to_u32(),
                    token.name()
                );
            }
            out.push_str("        ]),\n");
        }
        let radius = match spec.radius.step() {
            Some(step) => format!("Radius::{}", step.to_ascii_uppercase()),
            None => format!(
                "Radius::new({}, {}).expect(\"corners in range\")",
                spec.radius.control(),
                spec.radius.surface()
            ),
        };
        let _ = writeln!(out, "        radius: {radius},");
        let _ = writeln!(out, "        density: Density::{:?},", spec.density);
        let _ = writeln!(out, "        font: Font::{:?},", spec.font);
        out.push_str("    };\n");
        if !extras.shape.is_default() {
            let _ = writeln!(out, "    let shape = {};", extras.shape.rust());
        }
        if !extras.roles.is_default() {
            let _ = writeln!(out, "    let roles = {};", extras.roles.rust());
        }
        let _ = writeln!(
            out,
            "    Theme::custom(ThemeId::parse(\"{}\").expect(\"a theme id\"), \"{name}\", spec)\n        .expect(\"every text pair reaches WCAG AA\")",
            self.id()
        );
        if !extras.shape.is_default() {
            out.push_str("        .with_shape(shape)\n        .expect(\"every value of the shape in range\")\n");
        }
        if !extras.roles.is_default() {
            out.push_str(
                "        .with_roles(roles)\n        .expect(\"every colour role reads\")\n",
            );
        }
        out.push_str("}\n");
        out
    }
}

/// One error for the whole file.
fn fields(at: &str, what: &str) -> ImportError {
    ImportError::Fields(vec![(at.to_owned(), what.to_owned())])
}

/// A key from the file, cut short and stripped of control characters, for a message.
pub(crate) fn clip(key: &str) -> String {
    clean_text(key, 40)
}

/// Whether `c` reorders the text around it: a bidirectional embedding,
/// override, isolate or mark. Text holding one can show one thing and be another.
pub(crate) fn reorders(c: char) -> bool {
    matches!(
        c,
        '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

/// `text` without control characters or characters that reorder text, then
/// without spaces at either end, at most `most` characters.
pub(crate) fn clean_text(text: &str, most: usize) -> String {
    let kept: String = text
        .chars()
        .filter(|c| !c.is_control() && !reorders(*c))
        .collect();
    let cut: String = kept.trim().chars().take(most).collect();
    cut.trim_end().to_owned()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn the_short_form_round_trips_every_built_in() {
        for theme in Theme::BUILT_IN {
            let form = to_form(theme.spec());
            assert_eq!(form.len(), FORM_LEN);
            assert!(
                form.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
                "{form}"
            );
            assert_eq!(from_form(&form).as_ref(), Some(theme.spec()));
        }
    }

    #[test]
    fn a_short_form_has_one_spelling() {
        let form = to_form(Theme::OCEAN.spec());
        for bad in [
            form.to_ascii_uppercase(),
            form.replacen("v1", "v2", 1),
            form.replacen("-d-", "-x-", 1),
            form.replacen("-g-", "-z-", 1),
            form.replacen("0406", "0904", 1),
            form.replacen("0406", "0604", 1),
            form.replacen("0406", "040a", 1),
            format!("{form}-"),
            form[1..].to_owned(),
            form.replacen('-', "_", 1),
            String::new(),
            "navree".to_owned(),
        ] {
            assert_eq!(from_form(&bad), None, "{bad}");
        }
        // A digit swapped for a non-hex letter, anywhere in the palettes.
        let mut bytes = form.clone().into_bytes();
        let at = FORM_LEN - 3;
        bytes[at] = b'g';
        assert_eq!(from_form(&String::from_utf8(bytes).unwrap()), None);
        // Multi-byte text of the right length.
        let wide = "é".repeat(FORM_LEN / 2);
        assert_eq!(from_form(&wide), None);
    }

    #[test]
    fn json_round_trips_and_names_its_schema() {
        let theme = Theme::custom(
            ThemeId::parse("agra").unwrap(),
            "Agra \"CRM\"",
            *Theme::SUNSET.spec(),
        )
        .unwrap();
        let json = theme.to_json();
        assert!(json.contains("\"schema\": \"navree-theme/1\""), "{json}");
        let back = Theme::from_json(&json).unwrap();
        assert_eq!(back.spec(), theme.spec());
        assert_eq!(back.name(), "Agra \"CRM\"");
        assert_eq!(back.id(), "agra");
        assert_eq!(back.key(), theme.key());
    }

    #[test]
    fn a_stored_theme_is_checked_field_by_field() {
        let good = Theme::custom(
            ThemeId::parse("agra").unwrap(),
            "Agra",
            *Theme::OCEAN.spec(),
        )
        .unwrap();
        let mut value: Value = serde_json::from_str(&good.to_json()).unwrap();
        value["dark"]["ink-0"] = Value::String("red;}body{display:none".into());
        value["light"]["fg"] = Value::String("url(javascript:alert(1))".into());
        value["radius"]["control"] = Value::String("40px".into());
        value["font"] = Value::String("Comic Sans".into());
        value["evil"] = Value::String("x".into());
        value["dark"]["--x"] = Value::String("#fff".into());
        value["id"] = Value::String("ocean".into());
        let Err(ImportError::Fields(errors)) = Theme::from_json(&value.to_string()) else {
            panic!("refused");
        };
        let at: Vec<&str> = errors.iter().map(|(at, _)| at.as_str()).collect();
        for expected in [
            "dark.ink-0",
            "light.fg",
            "radius",
            "font",
            "evil",
            "dark.--x",
            "id",
        ] {
            assert!(at.contains(&expected), "{expected} in {at:?}");
        }
        for bad in [
            "",
            "[]",
            "null",
            "{",
            "\"theme\"",
            &"x".repeat(JSON_MOST + 1),
        ] {
            assert!(
                matches!(Theme::from_json(bad), Err(ImportError::Fields(_))),
                "{bad:.20}"
            );
        }
        // A missing token is named.
        let mut missing: Value = serde_json::from_str(&good.to_json()).unwrap();
        missing["light"].as_object_mut().unwrap().remove("ring");
        let Err(ImportError::Fields(errors)) = Theme::from_json(&missing.to_string()) else {
            panic!("refused");
        };
        assert_eq!(
            errors,
            vec![("light.ring".to_owned(), "Missing.".to_owned())]
        );
    }

    #[test]
    fn a_stored_theme_whose_text_fails_is_refused_with_the_pairs() {
        let good = Theme::custom(
            ThemeId::parse("agra").unwrap(),
            "Agra",
            *Theme::NAVREE.spec(),
        )
        .unwrap();
        let mut value: Value = serde_json::from_str(&good.to_json()).unwrap();
        value["light"]["fg-3"] = Value::String("#dddddd".into());
        match Theme::from_json(&value.to_string()) {
            Err(ImportError::Contrast(list)) => {
                assert!(
                    list.iter()
                        .any(|s| s.pair.text == crate::theme::Paint::Token(Token::Fg3)
                            && s.side == Side::Light)
                );
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn fields_lists_the_tops_values_and_each_palettes_colours() {
        use crate::theme::{ThemeFieldGroup, fields};

        let count = |group| fields().iter().filter(|field| field.group == group).count();
        let held = |what: fn(&Holds) -> bool| TOP.iter().filter(|(_, holds)| what(holds)).count();
        assert_eq!(
            count(ThemeFieldGroup::Top),
            held(|holds| matches!(holds, Holds::Value(_))) + CORNERS.len()
        );
        assert_eq!(
            count(ThemeFieldGroup::Palette),
            held(|holds| matches!(holds, Holds::Palette)) * TOKEN_COUNT
        );
    }

    #[test]
    fn ids_are_strict() {
        for good in ["agra", "a", "agra-2", "x1"] {
            assert!(ThemeId::parse(good).is_ok(), "{good}");
        }
        for bad in [
            "",
            "Agra",
            "1acme",
            "-agra",
            "agra-",
            "ac--me",
            "ac me",
            "agra!",
            "AGRA",
            "navree",
            "ocean",
            "custom",
            &"a".repeat(33),
            "acmé",
            "a\"b",
            "a<b",
        ] {
            assert!(ThemeId::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn rust_export_names_every_token_and_quotes_the_name() {
        let theme = Theme::custom(
            ThemeId::parse("agra-crm").unwrap(),
            "Agra \"CRM\"\\",
            *Theme::VIOLET.spec(),
        )
        .unwrap();
        let rust = theme.to_rust("navree::ui");
        assert!(
            rust.contains("pub fn agra_crm_theme() -> Theme {"),
            "{rust}"
        );
        assert!(rust.contains("use navree::ui::theme::{"), "{rust}");
        assert!(rust.contains(r#""Agra \"CRM\"\\""#), "{rust}");
        assert_eq!(rust.matches("), // ").count(), TOKEN_COUNT * 2, "{rust}");
        assert!(rust.contains("radius: Radius::DEFAULT,"), "{rust}");
    }

    /// A theme with every knob of 1.8.1 and of colour roles/tones set to its longest valid value.
    /// Later jobs extend this helper with their own knobs so no buildable theme can exceed
    /// [`FORM_MOST`] or fail to serve.
    pub(crate) fn every_knob_theme() -> Theme {
        use crate::theme::{
            ActivitySizes, ButtonFocusLook, CardLook, CardSizes, ChipSizes, ComposerSizes,
            ControlSizes, Corner, Corners, Elevation, EmptyLook, EmptySizes, Face, FactLabelLook,
            FieldFocusLook, FieldSizes, GroupLabelLook, Looks, NavCurrentLook, PageSizes, Rgb,
            Shadow, Shadows, SidebarCountLook, SidebarSizes, Sizes, TableSizes, TextStyle,
            ToastActionLook, ToastLook, TopbarSizes, TypeScale,
        };
        use crate::theme::{RecordSizes, TabSizes};

        let style = TextStyle::px(72)
            .line(2.0)
            .weight(700)
            .tracking(0.1)
            .face(Face::Display);
        let type_scale = TypeScale::new()
            .page_title(style)
            .h1(style)
            .h2(style)
            .h3(style)
            .h4(style)
            .card_title(style)
            .brand(style)
            .body(style)
            .label(style)
            .button(style)
            .badge(style)
            .input(style)
            .breadcrumb(style)
            .stat_value(style)
            .table_head(style)
            .sidebar_user(style)
            .page_title_mono(style)
            .item_title(style)
            .item_description(style)
            .stat_hero(style)
            .small(style)
            .caption(style)
            .sidebar_label(style)
            .segment(style)
            .timeline_time(style)
            .timeline_title(style)
            .timeline_detail(style)
            .fact_label(style)
            .fact_value(style)
            .fact_detail(style)
            .auth_brand(style)
            .auth_heading(style)
            .auth_lead(style)
            .auth_input(style)
            .auth_link(style)
            .stepper_value(style)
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
            .touch_input(style)
            .tab(style)
            .tab_current(style)
            .tab_count(style)
            .record_meta(style)
            .step(style)
            .step_caption(style)
            .callout_title(style)
            .radial(style)
            .activity(style)
            .activity_title(style)
            .activity_meta(style)
            .activity_time(style)
            .divider(style)
            .composer_kind(style)
            .badge_lg(style)
            .avatar(style)
            .avatar_xs(style)
            .avatar_sm(style)
            .avatar_lg(style)
            .alert_title(style)
            .strong(style)
            .button_sm(style)
            .callout_body(style)
            .tag(style);

        let shape = Shape::new()
            .corners(
                Corners::new()
                    .button(Corner::Pill)
                    .badge(Corner::Pill)
                    .toggle(Corner::Pill)
                    .avatar(Corner::Pill)
                    .field(Corner::Px(32))
                    .nav(Corner::Px(32))
                    .card(Corner::Px(32))
                    .panel(Corner::Px(32))
                    .overlay(Corner::Px(32))
                    .sidebar_card(Corner::Px(32))
                    .toast(Corner::Px(32))
                    .chip(Corner::Px(32))
                    .count(Corner::Px(32))
                    .empty_media(Corner::Px(32))
                    .tab_count(Corner::Px(32))
                    .tag(Corner::Px(32))
                    .activity(Corner::Px(32))
                    .activity_inset(Corner::Px(32))
                    .composer(Corner::Px(32))
                    .record(Corner::Px(32)),
            )
            .type_scale(type_scale)
            .sizes(
                Sizes::new()
                    .controls(ControlSizes::new().xs(64).sm(64).md(64).lg(64))
                    .fields(
                        FieldSizes::new()
                            .xs(64)
                            .sm(64)
                            .md(64)
                            .lg(64)
                            .padding_x(32)
                            .label_gap(16)
                            .textarea_min_height(160)
                            .touch_height(64),
                    )
                    .badge_height(40)
                    .avatar(64)
                    .badge_padding_x(16)
                    .badge_compact_height(40)
                    .badge_compact_padding_x(16)
                    .badge_height_lg(40)
                    .badge_padding_x_lg(16)
                    .badge_gap_lg(16)
                    .badge_padding_start_lg(16)
                    .focus_offset(8)
                    .icon_stroke(3.0)
                    .segment_height(64)
                    .timeline_time_width(160)
                    .sidebar(
                        SidebarSizes::new()
                            .width(400)
                            .inset_y(64)
                            .inset_x(64)
                            .gap(64)
                            .item_height(64)
                            .label_height(64)
                            .label_padding_bottom(32)
                            .item_padding_x(32)
                            .item_gap(32)
                            .user_height(96)
                            .user_padding_x(32)
                            .user_gap(32)
                            .card_padding(64)
                            .rail_width(96)
                            .count_height(32)
                            .rule_dot(8)
                            .rule_gap(16),
                    )
                    .topbar(TopbarSizes::new().height(96).inset_x(64).phone_height(96))
                    .page(
                        PageSizes::new()
                            .padding_top(96)
                            .padding_x(96)
                            .padding_bottom(96)
                            .gap(64)
                            .max_width(2400),
                    )
                    .cards(
                        CardSizes::new()
                            .padding(64)
                            .stat_padding_y(64)
                            .stat_padding_x(64)
                            .record_padding_y(32)
                            .record_padding_x(32),
                    )
                    .tables(
                        TableSizes::new()
                            .row_height(96)
                            .head_height(96)
                            .padding_x(48)
                            .padding_y(48),
                    )
                    .focus_ring_gap(4)
                    .focus_ring_width(4)
                    .focus_halo(8)
                    .empty(EmptySizes::new().padding_y(64).padding_x(64).media(64))
                    .chips(
                        ChipSizes::new()
                            .height(40)
                            .padding_start(16)
                            .padding_end(16)
                            .gap(16),
                    )
                    .stack_gap(32)
                    .stack_inner_gap(8)
                    .avatar_xs(48)
                    .alert_gap(32)
                    .record(
                        RecordSizes::new()
                            .gap(32)
                            .fact_gap_x(48)
                            .fact_gap_y(32)
                            .fact_height(48)
                            .step_mark(48)
                            .select_menu_width(480)
                            .pip(32)
                            .callout_icon(64)
                            .item_min_height(96)
                            .check_height(64)
                            .tag_height(48),
                    )
                    .tabs(
                        TabSizes::new()
                            .height(64)
                            .padding_x(32)
                            .gap(24)
                            .list_gap(32)
                            .line_inset(32)
                            .count_height(32)
                            .count_padding_x(16),
                    )
                    .activity(
                        ActivitySizes::new()
                            .padding(32)
                            .compact_padding(32)
                            .gap(32)
                            .kind(48)
                            .row_gap(24)
                            .stream_gap(32)
                            .inset_y(24)
                            .inset_x(32)
                            .track_height(12)
                            .file_height(64)
                            .divider_gap(32),
                    )
                    .composer(
                        ComposerSizes::new()
                            .kind_height(64)
                            .kind_padding_x(32)
                            .text_min_height(320)
                            .padding_y(32)
                            .padding_x(32)
                            .foot_gap(32),
                    ),
            )
            .elevation(Elevation::Soft)
            .shadows({
                // Two layers, each with a dark geometry of its own: the longest a shadow is.
                let two = Shadow::new()
                    .inset_layer(-32, 64, 96, 32, (Rgb::WHITE, 100), (Rgb::BLACK, 100))
                    .dark_inset_geometry(32, 64, 96, 32)
                    .layer(32, -32, 0, -32, (Rgb::BLACK, 0), (Rgb::WHITE, 50))
                    .dark_geometry(-32, -32, 0, -32);
                Shadows::new()
                    .raised(two)
                    .floating(two)
                    .card(two)
                    .scrim((Rgb::BLACK, 55), (Rgb::BLACK, 72))
            })
            .looks(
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
                    .fact_label(FactLabelLook::AsWritten),
            );

        let roles = super::super::roles::tests::every_role_and_tone();
        Theme::NAVREE
            .renamed(ThemeId::parse("every-knob").unwrap(), "Every knob")
            .with_shape(shape)
            .expect("every shape value in range")
            .with_roles(roles)
            .expect("every role and tone reads")
    }

    #[test]
    fn the_every_knob_theme_is_exact_form_most_is_served_and_fits_in_a_cookie() {
        use crate::theme::{Appearance, Mode, css};
        use http::{HeaderMap, StatusCode};

        let theme = every_knob_theme();
        let form = theme.short_form();
        assert_eq!(
            form.len(),
            FORM_MOST,
            "short form length must match FORM_MOST"
        );
        // The cookie holds the form plus the mode, and the whole Set-Cookie header (~81 bytes of
        // framing with `; Secure`) must stay inside RFC 6265's 4096-byte cookie limit.
        const { assert!(FORM_MOST + 16 < 4000) };

        let url = theme.stylesheet().unwrap();
        let file = url.strip_prefix(&format!("{}/", css::SHEET_ROOT)).unwrap();
        let response = css::respond(file, &HeaderMap::new());
        assert_eq!(response.status(), StatusCode::OK, "must serve 200, not 404");

        let appearance = Appearance::new(theme.clone(), Mode::System);
        let value = appearance.to_value();
        assert!(value.len() < 4000, "{}", value.len());
        assert!(
            crate::theme::appearance_cookie(&appearance).len() + "; Secure".len() < 4096,
            "Set-Cookie exceeds 4096 bytes"
        );
        let parsed = Appearance::parse(&value).expect("Appearance::parse reads back every-knob");
        assert_eq!(parsed.mode(), Mode::System);
        assert_eq!(parsed.theme().key(), theme.key());
        assert_eq!(parsed.theme().shape(), theme.shape());
        assert_eq!(parsed.theme().roles(), theme.roles());

        let json = theme.to_json();
        // A theme that sets every value leaves room under the most a stored theme may hold.
        assert!(
            json.len() * 3 <= JSON_MOST * 2,
            "the every-knob JSON is {} bytes, more than two thirds of JSON_MOST",
            json.len()
        );
        let from_json = Theme::from_json(&json).expect("JSON round-trips every-knob");
        assert_eq!(from_json.key(), theme.key());
        assert_eq!(from_json.shape(), theme.shape());
        assert_eq!(from_json.roles(), theme.roles());

        let rust = theme.to_rust("navree::ui");
        assert!(rust.contains("ButtonRoles::new()"), "{rust}");
        assert!(rust.contains("FieldRoles::new()"), "{rust}");
        assert!(rust.contains("TableRoles::new()"), "{rust}");
        assert!(rust.contains("ShellRoles::new()"), "{rust}");
        assert!(rust.contains("FeedbackRoles::new()"), "{rust}");
        assert!(rust.contains("ChipRoles::new()"), "{rust}");
        assert!(rust.contains("RecordRoles::new()"), "{rust}");
        assert!(rust.contains("TabRoles::new()"), "{rust}");
        assert!(rust.contains("TextRoles::new()"), "{rust}");
        assert!(
            rust.contains(".dark_inset_geometry(32, 64, 96, 32)"),
            "{rust}"
        );
        assert!(rust.contains(".record(RecordSizes::new()"), "{rust}");
        assert!(rust.contains(".tabs(TabSizes::new()"), "{rust}");
        assert!(rust.contains("Tones::new()"), "{rust}");
    }
}
