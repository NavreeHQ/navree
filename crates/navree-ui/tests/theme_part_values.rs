//! A theme's values for looks a design's boards draw that the toolkit drew one way only: the
//! initials of each avatar size and the extra small avatar's side, an alert's colours, gap and
//! title, strong text, the small button's type, a callout's line and words, a tag's type, a
//! record header's corner, the selected chip's text, a radial's figure, and a shadow layer drawn
//! inset or at a geometry of its own in dark mode. Each is written as a custom property the
//! stylesheet reads with the toolkit's own value behind it, carried by the short form, the
//! stored theme and the Rust export, and checked; a theme that sets none writes none.

use navree_ui::theme::{
    ChipRoles, Corner, Corners, FeedbackRoles, ImportError, RecordRoles, Rgb, Roles, Shadow,
    Shadows, Shape, Sizes, TextRoles, TextStyle, Theme, ThemeId, TypeScale,
};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

/// The toolkit's stylesheet sources: the ones every page loads and each module's own.
fn sources() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
        .unwrap()
        .chain(std::fs::read_dir(root.join("extra")).unwrap())
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "css"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap().replace("\r\n", "\n"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A card's shadow as a design's boards draw it: two soft layers in light mode, and in dark
/// mode a faint highlight inside the top edge over one deeper layer.
fn card_shadow() -> Shadow {
    Shadow::new()
        .layer(0, 1, 2, 0, (Rgb::hex(0x0f0d15), 4), (Rgb::WHITE, 3))
        .dark_inset_geometry(0, 1, 0, 0)
        .layer(0, 2, 8, -2, (Rgb::hex(0x0f0d15), 7), (Rgb::BLACK, 30))
        .dark_geometry(0, 1, 2, 0)
}

fn shape() -> Shape {
    Shape::new()
        .corners(Corners::new().record(Corner::Px(12)))
        .type_scale(
            TypeScale::new()
                .avatar(TextStyle::new().weight(500).tracking(0.02))
                .avatar_xs(TextStyle::px(10).line(1.2))
                .avatar_sm(TextStyle::px(11))
                .avatar_lg(TextStyle::px(16).weight(600))
                .alert_title(TextStyle::px(14).line(1.43).weight(600))
                .strong(TextStyle::new().weight(600))
                .button_sm(TextStyle::new().line(1.38))
                .callout_body(TextStyle::px(12).line(1.33).weight(400))
                .tag(TextStyle::px(11).line(1.45).weight(600)),
        )
        .sizes(Sizes::new().avatar_xs(16).alert_gap(8))
        .shadows(
            Shadows::new()
                .card(card_shadow())
                .raised(Shadow::new().inset_layer(0, 1, 0, 0, (Rgb::WHITE, 60), (Rgb::WHITE, 6))),
        )
}

fn roles() -> Roles {
    Roles::new()
        .feedback(
            FeedbackRoles::new()
                .alert_fill(Rgb::hex(0xf9f9f9), Rgb::hex(0x1b1824))
                .alert_line(Rgb::hex(0xe8e8ea), Rgb::hex(0x2d2a35))
                .alert_title_text(Rgb::hex(0x1d1929), Rgb::hex(0xf4f4f5)),
        )
        .chips(ChipRoles::new().current_text(Rgb::hex(0x0f0d15), Rgb::hex(0xffffff)))
        .record(
            RecordRoles::new()
                .callout_line(Rgb::hex(0xfde2cc), Rgb::hex(0x4a2a12))
                .radial_text(Rgb::hex(0x0f0d15), Rgb::hex(0xffffff)),
        )
        .text(TextRoles::new().strong(Rgb::hex(0x0f0d15), Rgb::hex(0xffffff)))
}

fn themed() -> Theme {
    agra()
        .with_shape(shape())
        .unwrap()
        .with_roles(roles())
        .unwrap()
}

/// The custom properties the theme's block sets that the plain theme's does not.
fn said(theme: &Theme) -> Vec<(String, String)> {
    let css = theme.css().unwrap();
    let plain = agra().css().unwrap();
    let block = css
        .lines()
        .find(|line| line.starts_with(&format!(":where([data-theme={}]){{", theme.key())))
        .unwrap();
    let body = &block[block.find('{').unwrap() + 1..block.len() - 1];
    body.split(';')
        .filter_map(|decl| decl.split_once(':'))
        .filter(|(name, _)| {
            !plain.contains(&format!(";{name}:")) && !plain.contains(&format!("{{{name}:"))
        })
        .map(|(name, value)| (name.trim_start_matches("--").to_owned(), value.to_owned()))
        .collect()
}

#[test]
fn every_value_is_written_and_read_by_the_stylesheet() {
    let theme = themed();
    let names = said(&theme);
    // 1 corner; 18 values of 9 kinds of text; 2 sizes; 2 shadows; 7 colours.
    assert_eq!(names.len(), 1 + 18 + 2 + 2 + 7, "{names:?}");
    let css = sources();
    for (name, _) in &names {
        assert!(
            css.contains(&format!("var(--{name}")),
            "{name} is read by no rule"
        );
    }
    let written = theme.css().unwrap();
    for property in [
        "--radius-record:12px",
        "--text-avatar-weight:500",
        "--text-avatar-xs-size:10px",
        "--text-alert-title-weight:600",
        "--text-strong-weight:600",
        "--text-button-sm-line:1.38",
        "--text-callout-body-size:12px",
        "--text-tag-size:11px",
        "--avatar-xs:16px",
        "--alert-gap:8px",
        "--alert:light-dark(#f9f9f9,#1b1824)",
        "--alert-line:light-dark(#e8e8ea,#2d2a35)",
        "--alert-title-fg:light-dark(#1d1929,#f4f4f5)",
        "--chip-current-fg:light-dark(#0f0d15,#ffffff)",
        "--callout-line:light-dark(#fde2cc,#4a2a12)",
        "--radial-fg:light-dark(#0f0d15,#ffffff)",
        "--strong-fg:light-dark(#0f0d15,#ffffff)",
    ] {
        assert!(written.contains(property), "{property}: {written}");
    }
}

#[test]
fn a_layer_with_a_dark_geometry_is_drawn_at_each_modes_own_and_an_inset_one_inside() {
    let written = themed().css().unwrap();
    // Each layer with a dark geometry is two: its own geometry in light mode's colour, clear in
    // dark mode, then its dark geometry clear in light mode.
    assert!(
        written.contains(
            "--shadow-card:0 1px 2px light-dark(rgb(15 13 21/4%),transparent),\
             inset 0 1px 0 light-dark(transparent,rgb(255 255 255/3%)),\
             0 2px 8px -2px light-dark(rgb(15 13 21/7%),transparent),\
             0 1px 2px light-dark(transparent,rgb(0 0 0/30%))"
        ),
        "{written}"
    );
    assert!(
        written.contains(
            "--shadow-raised:inset 0 1px 0 light-dark(rgb(255 255 255/60%),rgb(255 255 255/6%))"
        ),
        "{written}"
    );
    // A shadow with neither is written as it was.
    let plain = agra()
        .with_shape(
            Shape::new().shadows(Shadows::new().card(Shadow::new().layer(
                0,
                1,
                2,
                0,
                (Rgb::BLACK, 5),
                (Rgb::BLACK, 30),
            ))),
        )
        .unwrap();
    assert!(
        plain
            .css()
            .unwrap()
            .contains("--shadow-card:0 1px 2px light-dark(rgb(0 0 0/5%),rgb(0 0 0/30%))"),
        "{}",
        plain.css().unwrap()
    );
}

#[test]
fn each_value_is_read_with_the_toolkits_own_behind_it() {
    let css = sources();
    for (name, fallback) in [
        ("radius-record", "var(--radius-card,var(--radius-lg)))"),
        ("avatar-xs", "1.25rem)"),
        ("alert-gap", ".125rem .625rem)"),
        ("alert", "var(--ink-1))"),
        ("alert-line", "var(--line-2))"),
        ("alert-title-fg", "var(--fg))"),
        ("text-alert-title-weight", "500)"),
        ("text-avatar-size", "12px)"),
        ("text-avatar-weight", "600)"),
        ("text-avatar-xs-size", "9px)"),
        ("text-avatar-sm-size", "10px)"),
        ("text-avatar-lg-size", "15px)"),
        ("text-avatar-xs-weight", "var(--text-avatar-weight,600))"),
        ("text-strong-weight", "500)"),
        ("text-button-sm-size", "13px)"),
        ("text-button-sm-line", "var(--text-button-line,1))"),
        ("text-callout-body-size", "var(--text-small-size,13px))"),
        ("text-callout-body-weight", "var(--text-small-weight,500))"),
        ("text-callout-body-line", "var(--text-small-line,1.38))"),
        ("text-tag-size", "var(--text-badge-size,12px))"),
        ("text-tag-line", "var(--text-badge-line,1.33))"),
        ("chip-current-fg", "var(--chip-fg,var(--fg)))"),
        ("callout-line", "var(--_cf))"),
        ("radial-fg", "var(--fg))"),
    ] {
        assert!(
            css.contains(&format!("var(--{name},{fallback}")),
            "{name} falls back to {fallback}"
        );
    }
    // Strong text's colour and the rest of its step are its own where a theme sets none: an
    // unset property draws what the text drew before, and the rule weighs nothing, so a muted,
    // toned or stepped text keeps its own.
    assert!(
        css.contains(":where([data-slot=text][data-strong]){color:var(--strong-fg);"),
        "{css}"
    );
    // The record header's steps strip follows its corner.
    assert!(css.contains(
        "border-radius:0 0 calc(var(--radius-record,var(--radius-card,var(--radius-lg))) - 1px)"
    ));
}

#[test]
fn a_theme_that_sets_none_of_them_writes_none() {
    let plain = agra().css().unwrap();
    for name in [
        "--radius-record",
        "--text-avatar",
        "--text-alert-title",
        "--text-strong",
        "--text-button-sm",
        "--text-callout-body",
        "--text-tag",
        "--avatar-xs",
        "--alert",
        "--chip-current-fg",
        "--callout-line",
        "--radial-fg",
        "--strong-fg",
        "--shadow-",
    ] {
        assert!(!plain.contains(name), "{name}");
    }
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_them() {
    let theme = themed();
    let form = theme.short_form();
    let back = Theme::from_short_form(form).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.roles(), theme.roles());
    assert_eq!(back.short_form(), form);
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    assert_eq!(stored.roles(), theme.roles());
    let json = theme.to_json();
    // The raised shadow's inset layer and the card's inset dark geometry.
    assert_eq!(json.matches(r#""inset": true"#).count(), 2, "{json}");
    assert_eq!(json.matches(r#""dark-geometry": {"#).count(), 2, "{json}");
    let rust = theme.to_rust("navree::ui");
    for call in [
        ".record(Corner::Px(12))",
        ".avatar_xs(",
        ".alert_title(",
        ".strong(",
        ".button_sm(",
        ".callout_body(",
        ".tag(",
        ".alert_gap(8)",
        ".dark_inset_geometry(0, 1, 0, 0)",
        ".dark_geometry(0, 1, 2, 0)",
        ".inset_layer(0, 1, 0, 0,",
        ".feedback(FeedbackRoles::new()",
        ".alert_title_text(",
        ".chips(ChipRoles::new()",
        ".current_text(",
        ".callout_line(",
        ".radial_text(",
        ".text(TextRoles::new()",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
}

#[test]
fn a_value_out_of_range_or_a_stray_dark_geometry_is_refused_by_its_name() {
    for (shape, name, rule) in [
        (
            Shape::new().sizes(Sizes::new().avatar_xs(8)),
            "avatar-xs",
            "This takes 12 to 48 px.",
        ),
        (
            Shape::new().sizes(Sizes::new().alert_gap(40)),
            "alert-gap",
            "This takes 0 to 32 px.",
        ),
        (
            Shape::new().shadows(Shadows::new().card(Shadow::new().dark_geometry(0, 1, 2, 0))),
            "shadow-card",
            "A dark geometry follows the layer it belongs to.",
        ),
    ] {
        match agra().with_shape(shape) {
            Err(ImportError::Fields(fields)) => {
                assert_eq!(fields, vec![(name.to_owned(), rule.to_owned())]);
            }
            other => panic!("{name}: {other:?}"),
        }
    }
    match agra().with_shape(
        Shape::new().shadows(
            Shadows::new().card(
                Shadow::new()
                    .layer(0, 1, 2, 0, (Rgb::BLACK, 5), (Rgb::BLACK, 30))
                    .dark_geometry(0, 99, 2, 0),
            ),
        ),
    ) {
        Err(ImportError::Fields(fields)) => {
            assert_eq!(fields.len(), 1, "{fields:?}");
            assert_eq!(fields[0].0, "shadow-card");
            assert!(fields[0].1.starts_with("A shadow's dark geometry takes"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn text_colours_that_fall_short_are_refused_by_their_name() {
    let faint = Rgb::hex(0xd4d4d4);
    let dark = Rgb::hex(0x2a2a2a);
    let refused = |roles: Roles| match agra().with_roles(roles) {
        Err(ImportError::Fields(fields)) => {
            fields.into_iter().map(|(name, _)| name).collect::<Vec<_>>()
        }
        other => panic!("{other:?}"),
    };
    for (roles, name) in [
        (
            Roles::new().feedback(FeedbackRoles::new().alert_title_text(faint, dark)),
            "alert-title-fg",
        ),
        (
            Roles::new().feedback(FeedbackRoles::new().alert_fill(Rgb::hex(0x3f3f46), dark)),
            "alert",
        ),
        (
            Roles::new().chips(ChipRoles::new().current_text(faint, dark)),
            "chip-current-fg",
        ),
        (
            Roles::new().record(RecordRoles::new().radial_text(faint, dark)),
            "radial-fg",
        ),
        (
            Roles::new().text(TextRoles::new().strong(faint, dark)),
            "strong-fg",
        ),
    ] {
        let names = refused(roles);
        assert!(names.iter().any(|n| n.contains(name)), "{name}: {names:?}");
    }
    // A line carries no meaning of its own: any colour is taken.
    assert!(
        agra()
            .with_roles(
                Roles::new()
                    .feedback(FeedbackRoles::new().alert_line(faint, dark))
                    .record(RecordRoles::new().callout_line(faint, dark))
            )
            .is_ok()
    );
}
