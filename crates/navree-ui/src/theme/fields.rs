//! Every field of a stored theme, for a tool that writes one: [`fields`].
//!
//! A design importer or a theme editor that writes a theme's JSON must know each field the
//! toolkit reads, so it can refuse a theme that leaves one to the toolkit's default by
//! accident. The list is built from the tables [`Theme::to_json`](super::Theme::to_json) and
//! [`Theme::from_json`](super::Theme::from_json) read and write by, so it names what they
//! name and can't drift from them: a field added to a table is listed with it.

use std::sync::LazyLock;

use super::{ColourError, Density, Font, Hue, LengthError, codec};

/// Where a field of a stored theme belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ThemeFieldGroup {
    /// The theme's own fields at the top of the stored theme: its schema, id and name, the two
    /// corners of its [`Radius`](super::Radius), its density and its font.
    Top,
    /// A colour of a palette, under `dark` or `light`: one in each for every
    /// [`Token`](super::Token).
    Palette,
    /// A value of the [`Shape`](super::Shape), under `shape`: a part's corner, a value of a kind
    /// of text, a size or the elevation.
    Shape,
    /// A [`Shadow`](super::Shadow) of the shape's [`Shadows`](super::Shadows), under `shape`.
    Shadow,
    /// A choice of the shape's [`Looks`](super::Looks), under `shape`.
    Look,
    /// A colour role of the [`Roles`](super::Roles), under `roles`: a plain role, a part of the
    /// inverse surface or a part's role.
    Role,
    /// A hue's colour or a status of the [`Tones`](super::Tones), under `roles.tones`.
    Tone,
}

/// What a field of a stored theme holds, and so the value it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ThemeFieldKind {
    /// The schema's name, exactly `"navree-theme/1"`.
    Schema,
    /// A [`ThemeId`](super::ThemeId).
    Id,
    /// The theme's name: 1 to 64 characters.
    Name,
    /// A corner of the theme's [`Radius`](super::Radius) in whole pixels, such as `"4px"`:
    /// controls take 0 to 8 and surfaces 0 to 12, no less than controls.
    Radius,
    /// A [`Density`] by its id.
    Density,
    /// A [`Font`] by its id.
    Font,
    /// A colour that [`Rgb::parse`](super::Rgb::parse) reads, such as `"#1a73e8"`.
    Colour,
    /// A [`Corner`](super::Corner): 0 to 32 px, such as `"12px"`, or `"pill"`.
    Corner,
    /// A text size: 10 to 72 px.
    Size,
    /// A line height: 1 to 2 (to two places, such as `"1.25"`), or 10 to 120 px (such as `"20px"`).
    Line,
    /// A weight: `"400"`, `"500"`, `"600"` or `"700"`.
    Weight,
    /// Tracking: -0.06 to 0.1 em, to three places, such as `"-0.01em"`.
    Tracking,
    /// A [`Face`](super::Face) by its id: `"text"`, `"display"` or `"mono"`.
    Face,
    /// A length in px.
    Length {
        /// The least it takes.
        least: u16,
        /// The most it takes.
        most: u16,
    },
    /// A stroke's width: 1 to 3 px, to two places, such as `"1.5"`.
    Stroke,
    /// The [`Elevation`](super::Elevation): `"soft"`. A theme without the field is flat.
    Elevation,
    /// A [`Shadow`](super::Shadow): an array of one or two layers, each with `x`, `y`, `blur`,
    /// `spread`, and a `light` and a `dark` side of a `colour` and an `alpha`; `inset` when it
    /// is drawn inside the part's edge, and a `dark-geometry` (`x`, `y`, `blur`, `spread` and
    /// `inset`) when dark mode draws it elsewhere.
    Shadow,
    /// A backdrop scrim: `{"light": {"colour": "#…", "alpha": 0..100}, "dark": {…}}`.
    Scrim,
    /// A look: one of its choices.
    Look {
        /// The choices, as a stored theme writes them, the toolkit's own first.
        choices: &'static [&'static str],
    },
    /// A colour for each palette: `{"light": "#…", "dark": "#…"}`.
    ColourPair,
    /// A [`Hue`] by its name.
    Hue,
}

impl ThemeFieldKind {
    /// The sentence [`Theme::from_json`](super::Theme::from_json) gives, at the field's
    /// [`path`](ThemeField::path), when the value isn't one of this kind.
    pub fn rule(self) -> String {
        match self {
            Self::Schema => format!("Expected \"{}\".", codec::SCHEMA),
            Self::Id => "Use lower-case letters, digits and single hyphens, starting with a letter, up to 32 characters."
                .to_owned(),
            Self::Name => "Give a name of 1 to 64 characters.".to_owned(),
            Self::Radius => LengthError::Format.to_string(),
            Self::Density => one_of(&Density::ALL.map(Density::id)),
            Self::Font => one_of(&Font::ALL.map(Font::id)),
            Self::Colour => ColourError::Format.to_string(),
            Self::Corner => "A corner takes 0 to 32 px, or a pill.".to_owned(),
            Self::Size => "A text size takes 10 to 72 px.".to_owned(),
            Self::Line => "A line height takes 1 to 2 (to two places), or 10 to 120 px.".to_owned(),
            Self::Weight => "A weight is 400, 500, 600 or 700.".to_owned(),
            Self::Tracking => "Tracking takes -0.06 to 0.1 em, to three places.".to_owned(),
            Self::Face => "A face is text, display or mono.".to_owned(),
            Self::Length { least, most } => format!("This takes {least} to {most} px."),
            Self::Stroke => "A stroke takes 1 to 3 px, to two places.".to_owned(),
            Self::Elevation => "An elevation is flat or soft.".to_owned(),
            Self::Shadow => "Give one or two shadow layers as an array.".to_owned(),
            Self::Scrim => "Give a light and a dark scrim colour and alpha (0 to 100).".to_owned(),
            Self::Look { choices } => one_of(choices),
            Self::ColourPair => "Give a light and a dark colour.".to_owned(),
            Self::Hue => one_of(&Hue::ALL.map(Hue::name)),
        }
    }
}

/// `Use a, b or c.`
fn one_of(choices: &[&str]) -> String {
    match choices {
        [] => String::new(),
        [only] => format!("Use {only}."),
        [first @ .., last] => format!("Use {} or {last}.", first.join(", ")),
    }
}

/// One field of a stored theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ThemeField {
    /// Where it belongs.
    pub group: ThemeFieldGroup,
    /// Its key, exactly as a stored theme writes it: `ink-0`, `radius-button`, `fill`.
    pub name: &'static str,
    /// Its keys from the top of a stored theme, joined by dots: where it is, and the place
    /// [`Theme::from_json`](super::Theme::from_json) names when it refuses its value, as in
    /// `dark.ink-0`, `shape.radius-button` and `roles.tones.blue.fill`.
    pub path: &'static str,
    /// What it holds.
    pub kind: ThemeFieldKind,
}

impl ThemeField {
    /// The sentence [`Theme::from_json`](super::Theme::from_json) gives, at the field's
    /// [`path`](Self::path), when its value isn't one of its kind.
    pub fn rule(&self) -> String {
        self.kind.rule()
    }
}

/// A field as a table gives it: its group, its path and its kind.
pub(crate) type Entry = (ThemeFieldGroup, String, ThemeFieldKind);

/// Every field of a stored theme ([`Theme::to_json`](super::Theme::to_json) and
/// [`Theme::from_json`](super::Theme::from_json)), in the order `to_json` builds them: the
/// top's fields, the dark palette's colours, the light palette's, the shape's values, its
/// shadows and its looks, then the roles and the tones. (The JSON text itself writes the keys of
/// each object in alphabetical order.) The top's fields and the palettes' are required; any
/// other field a theme leaves out is drawn as the toolkit draws it.
///
/// ```
/// use navree_ui::theme::{Theme, ThemeFieldGroup, ThemeFieldKind, fields};
///
/// let card = fields()
///     .iter()
///     .find(|field| field.path == "shape.radius-card")
///     .unwrap();
/// assert_eq!(card.group, ThemeFieldGroup::Shape);
/// assert_eq!(card.name, "radius-card");
/// assert_eq!(card.kind, ThemeFieldKind::Corner);
///
/// // A theme's JSON leaves a field to the toolkit when it doesn't write it.
/// let json: serde_json::Value = serde_json::from_str(&Theme::OCEAN.to_json()).unwrap();
/// let left: Vec<&str> = fields()
///     .iter()
///     .filter(|field| json.pointer(&format!("/{}", field.path.replace('.', "/"))).is_none())
///     .map(|field| field.path)
///     .collect();
/// assert!(left.contains(&"shape.radius-card"));
/// assert!(!left.contains(&"dark.ink-0"));
/// ```
pub fn fields() -> &'static [ThemeField] {
    static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
        let mut out = Vec::new();
        codec::field_entries(&mut out);
        out
    });
    static FIELDS: LazyLock<Vec<ThemeField>> = LazyLock::new(|| {
        ENTRIES
            .iter()
            .map(|(group, path, kind)| ThemeField {
                group: *group,
                name: path.rsplit('.').next().unwrap_or(path.as_str()),
                path,
                kind: *kind,
            })
            .collect()
    });
    &FIELDS
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::{Value, json};

    use super::*;
    use crate::theme::codec::tests::every_knob_theme;
    use crate::theme::{ImportError, Theme};

    /// A theme with every value set, as stored: each of its colours reads.
    fn every_value() -> Value {
        serde_json::from_str(&every_knob_theme().to_json()).expect("a stored theme is JSON")
    }

    /// The value at `path` in `root`, made with the objects above it when missing.
    fn at<'a>(root: &'a mut Value, path: &str) -> &'a mut Value {
        path.split('.').fold(root, |value, key| &mut value[key])
    }

    /// Values of `field`'s kind a theme takes. A colour is the one `theme` has, in capitals, so
    /// every pair keeps its contrast; the rest are the ends of the kind's range and between.
    fn valid(field: &ThemeField, theme: &Value) -> Vec<Value> {
        let own = theme
            .pointer(&format!("/{}", field.path.replace('.', "/")))
            .unwrap_or_else(|| panic!("{} is in a theme with every value", field.path));
        let text = |values: &[&str]| -> Vec<Value> { values.iter().map(|v| json!(v)).collect() };
        match field.kind {
            ThemeFieldKind::Schema => text(&["navree-theme/1"]),
            ThemeFieldKind::Id => text(&["agra", "a", "agra-crm-2"]),
            ThemeFieldKind::Name => vec![json!("Agra"), json!("a".repeat(64))],
            // A control corner no surface is below, and a surface corner no control is above.
            ThemeFieldKind::Radius if field.name == "control" => text(&["0px", "0"]),
            ThemeFieldKind::Radius => text(&["12px", "12"]),
            ThemeFieldKind::Density => text(&Density::ALL.map(Density::id)),
            ThemeFieldKind::Font => text(&Font::ALL.map(Font::id)),
            ThemeFieldKind::Colour => {
                vec![own.clone(), json!(own.as_str().unwrap().to_uppercase())]
            }
            ThemeFieldKind::Corner => text(&["0px", "32px", "pill"]),
            ThemeFieldKind::Size => text(&["10px", "72px"]),
            ThemeFieldKind::Line => text(&["1", "2", "1.25", "10px", "120px"]),
            ThemeFieldKind::Weight => text(&["400", "500", "600", "700"]),
            ThemeFieldKind::Tracking => text(&["-0.06em", "0.1em", "0em"]),
            ThemeFieldKind::Face => text(&["text", "display", "mono"]),
            ThemeFieldKind::Length { least, most } => {
                vec![json!(format!("{least}px")), json!(format!("{most}px"))]
            }
            ThemeFieldKind::Stroke => text(&["1", "3", "1.5"]),
            ThemeFieldKind::Elevation => text(&["soft"]),
            ThemeFieldKind::Shadow => vec![
                json!([{"x": -32, "y": 64, "blur": 96, "spread": 32,
                    "light": {"colour": "#000000", "alpha": 100},
                    "dark": {"colour": "#ffffff", "alpha": 0}}]),
                own.clone(),
                json!([{"x": 0, "y": 1, "blur": 2, "spread": 0,
                    "light": {"colour": "#0f0d15", "alpha": 4},
                    "dark": {"colour": "#ffffff", "alpha": 3}, "inset": true,
                    "dark-geometry": {"x": 32, "y": -32, "blur": 0, "spread": -32, "inset": true}}]),
            ],
            ThemeFieldKind::Scrim => vec![
                json!({"light": {"colour": "#000000", "alpha": 55},
                    "dark": {"colour": "#050409", "alpha": 64}}),
                own.clone(),
            ],
            ThemeFieldKind::Look { choices } => text(choices),
            ThemeFieldKind::ColourPair => vec![own.clone()],
            ThemeFieldKind::Hue => text(&Hue::ALL.map(Hue::name)),
        }
    }

    /// A value of `field`'s shape that its kind refuses: past its range where it has one.
    fn invalid(field: &ThemeField) -> Value {
        match field.kind {
            ThemeFieldKind::Schema => json!("navree-theme/2"),
            ThemeFieldKind::Id => json!("Agra"),
            ThemeFieldKind::Name => json!("a".repeat(65)),
            ThemeFieldKind::Radius => json!("4em"),
            ThemeFieldKind::Density => json!("dense"),
            ThemeFieldKind::Font => json!("comic"),
            ThemeFieldKind::Colour => json!("red"),
            ThemeFieldKind::Corner => json!("33px"),
            ThemeFieldKind::Size => json!("9px"),
            ThemeFieldKind::Line => json!("2.01"),
            ThemeFieldKind::Weight => json!("450"),
            ThemeFieldKind::Tracking => json!("0.101em"),
            ThemeFieldKind::Face => json!("serif"),
            ThemeFieldKind::Length { most, .. } => json!(format!("{}px", most + 1)),
            ThemeFieldKind::Stroke => json!("3.01"),
            // A theme says flat by leaving the field out.
            ThemeFieldKind::Elevation => json!("flat"),
            ThemeFieldKind::Shadow => json!("soft"),
            ThemeFieldKind::Scrim => json!("dark"),
            ThemeFieldKind::Look { .. } => json!("none"),
            ThemeFieldKind::ColourPair => json!("#000000"),
            ThemeFieldKind::Hue => json!("teal"),
        }
    }

    #[test]
    fn every_field_takes_each_value_of_its_kind() {
        let theme = every_value();
        let samples: Vec<Vec<Value>> = fields().iter().map(|f| valid(f, &theme)).collect();
        let rounds = samples.iter().map(Vec::len).max().unwrap_or(0);
        // Each round gives every field one of its values, its last once it has no more.
        for round in 0..rounds {
            let mut json = theme.clone();
            for (field, values) in fields().iter().zip(&samples) {
                *at(&mut json, field.path) = values[round.min(values.len() - 1)].clone();
            }
            if let Err(why) = Theme::from_json(&json.to_string()) {
                panic!("round {round}: {why}");
            }
        }
    }

    #[test]
    fn every_field_refuses_a_value_not_of_its_kind_by_its_path_and_rule() {
        let theme = every_value();
        for field in fields() {
            let mut json = theme.clone();
            let value = invalid(field);
            *at(&mut json, field.path) = value.clone();
            match Theme::from_json(&json.to_string()) {
                Err(ImportError::Fields(errors)) => assert_eq!(
                    errors,
                    vec![(field.path.to_owned(), field.rule())],
                    "{} = {value}",
                    field.path
                ),
                other => panic!("{} = {value}: {other:?}", field.path),
            }
        }
    }

    /// The path of every value under `value` that isn't an object, or that `fields` names.
    fn written(value: &Value, path: &str, fields: &BTreeSet<&str>, out: &mut Vec<String>) {
        match value {
            Value::Object(map) if !fields.contains(path) => {
                for (key, inner) in map {
                    let inner_path = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    written(inner, &inner_path, fields, out);
                }
            }
            _ => out.push(path.to_owned()),
        }
    }

    #[test]
    fn a_theme_with_every_value_writes_every_field_and_nothing_else() {
        let paths: BTreeSet<&str> = fields().iter().map(|field| field.path).collect();
        let mut keys = Vec::new();
        written(&every_value(), "", &paths, &mut keys);
        for key in &keys {
            assert!(
                paths.contains(key.as_str()),
                "{key} is written but not a field"
            );
        }
        let keys: BTreeSet<&str> = keys.iter().map(String::as_str).collect();
        let unwritten: Vec<&&str> = paths.difference(&keys).collect();
        assert!(unwritten.is_empty(), "never written: {unwritten:?}");
    }

    #[test]
    fn every_field_is_listed_once_under_its_group_by_its_key() {
        let mut seen = BTreeSet::new();
        for field in fields() {
            assert!(seen.insert(field.path), "{} is listed twice", field.path);
            assert_eq!(field.path.rsplit('.').next(), Some(field.name));
            let under = match field.group {
                ThemeFieldGroup::Top => "",
                ThemeFieldGroup::Palette if field.path.starts_with("dark.") => "dark.",
                ThemeFieldGroup::Palette => "light.",
                ThemeFieldGroup::Shape | ThemeFieldGroup::Shadow | ThemeFieldGroup::Look => {
                    "shape."
                }
                ThemeFieldGroup::Role => "roles.",
                ThemeFieldGroup::Tone => "roles.tones.",
            };
            assert!(field.path.starts_with(under), "{}", field.path);
            assert!(
                field.group == ThemeFieldGroup::Tone || !field.path.starts_with("roles.tones."),
                "{}",
                field.path
            );
        }
        // The groups come in the order a stored theme is built.
        let groups: Vec<ThemeFieldGroup> = fields().iter().map(|field| field.group).collect();
        let mut runs = groups.clone();
        runs.dedup();
        assert_eq!(
            runs,
            [
                ThemeFieldGroup::Top,
                ThemeFieldGroup::Palette,
                ThemeFieldGroup::Shape,
                ThemeFieldGroup::Shadow,
                ThemeFieldGroup::Look,
                ThemeFieldGroup::Role,
                ThemeFieldGroup::Tone,
            ]
        );
    }

    #[test]
    fn a_rule_lists_the_choices_of_a_kind_of_choice() {
        assert_eq!(
            ThemeFieldKind::Density.rule(),
            "Use compact, default or comfortable."
        );
        assert_eq!(
            ThemeFieldKind::Font.rule(),
            "Use geist, system, humanist, geometric or serif."
        );
        assert_eq!(
            ThemeFieldKind::Hue.rule(),
            "Use blue, cyan, green, yellow, orange, red, pink, purple or gray."
        );
        assert_eq!(
            ThemeFieldKind::Look {
                choices: &["flat", "raised"]
            }
            .rule(),
            "Use flat or raised."
        );
        assert_eq!(
            ThemeFieldKind::Schema.rule(),
            "Expected \"navree-theme/1\"."
        );
    }
}
