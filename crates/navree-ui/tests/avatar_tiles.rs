//! An avatar filled with a tone: its markup, that the contrast of every built-in tone's fill
//! with the ink drawn on it is checked in light and dark, that a theme in which one cannot pass
//! is refused, and the avatar's size as a theme size that travels with the theme.

use navree_ui::theme::{
    ImportError, Paint, PairKind, Rgb, Shape, Side, Sizes, Theme, ThemeId, Token, pairs,
};
use navree_ui::{Avatar, AvatarShape, Tone, render};

fn html(avatar: Avatar) -> String {
    render(&avatar.into())
}

#[test]
fn a_tile_filled_with_a_tone_writes_the_tone_and_the_fill() {
    assert_eq!(
        html(Avatar::initials("Narmada Roadways").solid_in(Tone::Info)),
        r#"<span data-slot="avatar" role="img" aria-label="Narmada Roadways" data-initials data-tone="info" data-solid>NR</span>"#
    );
    // A named tone, a size and a circle go along with it.
    let named = html(
        Avatar::initials("Kaveri Cargo")
            .solid_in(Tone::named("cyan"))
            .shape(AvatarShape::Circle),
    );
    assert!(
        named.contains(r#"data-tone="cyan" data-solid data-shape="circle""#),
        "{named}"
    );
}

/// A neutral tone is the accent's fill, as `solid` draws it, and `solid` with a tint's tone is
/// as it always was.
#[test]
fn a_neutral_tone_is_the_accents_fill_and_solid_then_tone_is_as_it_was() {
    assert_eq!(
        html(Avatar::initials("Staff").solid_in(Tone::Neutral)),
        html(Avatar::initials("Staff").solid())
    );
    assert!(!html(Avatar::initials("Staff").solid().tone(Tone::Info)).contains("data-tone"));
}

/// The ink drawn on a tone's fill is the page's own ground, and the theme builder checks it on
/// every tone the stylesheet fills: the status tones, violet, cyan and rose, the quiet one and
/// the orange one, which is the warning and the danger colours mixed.
#[test]
fn every_tone_fill_is_a_pair_every_theme_is_checked_for() {
    let listed = |tone: Paint| {
        pairs().iter().any(|pair| {
            pair.text == Paint::Token(Token::Ink0)
                && pair.on == tone
                && pair.kind == PairKind::Text
                && pair.min >= 4.5
        })
    };
    for tone in [
        Token::Success,
        Token::Amber,
        Token::Danger,
        Token::Info,
        Token::Violet,
        Token::Cyan,
        Token::Rose,
        Token::Fg3,
    ] {
        assert!(listed(Paint::Token(tone)), "{tone:?}");
    }
    assert!(listed(Paint::Mix(Token::Amber, 60, Token::Danger)));
    // Every built-in theme passes each of them, light and dark.
    for theme in Theme::BUILT_IN {
        for pair in pairs() {
            if pair.text != Paint::Token(Token::Ink0) {
                continue;
            }
            for (palette, side) in [
                (&theme.spec().light, Side::Light),
                (&theme.spec().dark, Side::Dark),
            ] {
                let ratio = pair.ratio(palette, side);
                assert!(
                    ratio >= pair.min,
                    "{}: {} on {} is {ratio:.2}:1 in {side:?}",
                    theme.id(),
                    pair.text.describe(),
                    pair.on.describe()
                );
            }
        }
    }
}

#[test]
fn a_theme_whose_tone_cannot_carry_its_fill_is_refused_by_name() {
    let mut spec = *Theme::NEUTRAL.spec();
    spec.light.set(Token::Info, Rgb::hex(0xfff2a0));
    let refused = Theme::custom(ThemeId::parse("pale-info").expect("an id"), "Pale", spec);
    match refused {
        Err(ImportError::Contrast(shortfalls)) => {
            // The fill's own pair is among what fails, in light and named by its two colours.
            assert!(
                shortfalls
                    .iter()
                    .any(|shortfall| shortfall.side == Side::Light
                        && shortfall.pair.text == Paint::Token(Token::Ink0)
                        && shortfall.pair.on == Paint::Token(Token::Info)),
                "{shortfalls:?}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_avatar_size_is_a_theme_size_that_travels_with_the_theme() {
    let theme = Theme::custom(
        ThemeId::parse("tiles").expect("an id"),
        "Tiles",
        *Theme::NEUTRAL.spec(),
    )
    .and_then(|theme| theme.with_shape(Shape::new().sizes(Sizes::new().avatar(30))))
    .expect("an avatar size is in range");
    let css = theme.css().expect("a theme of your own has a sheet");
    assert!(css.contains("--avatar:30px"), "{css}");
    let back = Theme::from_short_form(theme.short_form()).expect("the short form reads");
    assert_eq!(back.shape(), theme.shape());
    let stored = Theme::from_json(&theme.to_json()).expect("the stored form reads");
    assert_eq!(stored.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    assert!(rust.contains(".avatar(30)"), "{rust}");
    // A size out of range is refused by its name, and a theme that sets none writes none.
    let too_big = Shape::new().sizes(Sizes::new().avatar(90));
    match Theme::custom(
        ThemeId::parse("huge").expect("an id"),
        "Huge",
        *Theme::NEUTRAL.spec(),
    )
    .and_then(|theme| theme.with_shape(too_big))
    {
        Err(ImportError::Fields(fields)) => assert_eq!(
            fields,
            vec![("avatar".to_owned(), "This takes 16 to 64 px.".to_owned())]
        ),
        other => panic!("{other:?}"),
    }
    let plain = Theme::custom(
        ThemeId::parse("plain").expect("an id"),
        "Plain",
        *Theme::NEUTRAL.spec(),
    )
    .expect("a plain theme");
    assert!(!plain.css().unwrap_or_default().contains("--avatar"));
}
