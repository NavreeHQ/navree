//! A stat as a tint of its tone and with a figure drawn large, and a theme's style for that figure.
//! A stat that asks for neither is held as it was drawn before.

use navree_ui::theme::{Face, Shape, TextStyle, Theme, ThemeId, TypeScale};
use navree_ui::{Stat, StatVariant, Tone, Uses, View, render};

fn html(stat: Stat) -> String {
    render(&stat.into())
}

fn uses(stat: Stat) -> Uses {
    View::new("x").body(stat).uses()
}

#[test]
fn a_stat_that_asks_for_neither_is_drawn_as_before_and_links_no_sheet() {
    let stat = || Stat::new("Balance", "₹1,24,000").tone(Tone::Success);
    let out = html(stat());
    assert!(
        out.starts_with(r#"<div data-slot="stat"><span data-slot="stat-label">Balance</span>"#),
        "{out}"
    );
    assert!(
        !out.contains("data-hero") && !out.contains("data-variant"),
        "{out}"
    );
    assert!(!uses(stat()).has(Uses::LOOKS));
    let inverse = html(stat().variant(StatVariant::Inverse));
    assert!(
        inverse.starts_with(r#"<div data-slot="stat" data-variant="inverse" data-inverse>"#),
        "{inverse}"
    );
}

#[test]
fn a_tinted_stat_names_its_look_and_carries_its_tone_on_the_tile() {
    for (tone, name) in [
        (Tone::Neutral, None),
        (Tone::Success, Some("success")),
        (Tone::Warning, Some("warning")),
        (Tone::Danger, Some("danger")),
        (Tone::Info, Some("info")),
    ] {
        let stat = Stat::new("You keep", "₹9,00,000")
            .tone(tone)
            .variant(StatVariant::Tinted);
        let out = html(stat.clone());
        assert!(
            out.starts_with(r#"<div data-slot="stat" data-variant="tinted""#),
            "{out}"
        );
        let on_root = out.split('>').next().unwrap_or("");
        assert_eq!(
            on_root.contains(&format!(r#"data-tone="{}""#, name.unwrap_or("-"))),
            name.is_some(),
            "{on_root}"
        );
        assert!(uses(stat).has(Uses::LOOKS));
    }
    // The tone is the app's to set before or after the look.
    let after = html(
        Stat::new("a", "1")
            .variant(StatVariant::Tinted)
            .tone(Tone::Danger),
    );
    assert!(
        after.contains(r#"data-variant="tinted" data-tone="danger""#),
        "{after}"
    );
}

#[test]
fn a_hero_stat_says_so_and_links_the_looks_sheet() {
    let stat = Stat::new("Balance", "₹1,24,000").hero();
    assert!(html(stat.clone()).starts_with(r#"<div data-slot="stat" data-hero>"#));
    assert!(uses(stat).has(Uses::LOOKS));
}

#[test]
fn a_theme_gives_the_hero_figure_a_style_and_the_sheet_keeps_the_figures_behind_it() {
    let agra = Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra");
    let theme =
        agra.clone()
            .with_shape(Shape::new().type_scale(
                TypeScale::new().stat_hero(TextStyle::px(42).weight(500).face(Face::Mono)),
            ))
            .unwrap();
    let css = theme.css().unwrap();
    assert!(css.contains("--text-stat-hero-size:42px"), "{css}");
    assert!(css.contains("--text-stat-hero-weight:500"), "{css}");
    assert!(!agra.css().unwrap().contains("stat-hero"));
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    let sheet = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/39-looks.css"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    let rule = sheet
        .lines()
        .find(|line| line.starts_with("[data-slot=stat][data-hero]"))
        .unwrap();
    assert!(
        rule.contains("font-size:var(--text-stat-hero-size,2rem)"),
        "{rule}"
    );
    assert!(
        rule.contains("var(--text-stat-hero-weight,var(--text-stat-value-weight,600))"),
        "{rule}"
    );
}
