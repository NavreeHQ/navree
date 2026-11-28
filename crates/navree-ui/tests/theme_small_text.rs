//! A theme's type scale has a small and a caption step: the help and error lines read the first,
//! a breadcrumb the first and a badge the second unless the theme gives them a style of their
//! own. A theme that sets neither writes what it wrote.

use navree_ui::theme::{Face, Shape, TextStyle, Theme, ThemeId, TypeScale};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn shaped(scale: TypeScale) -> Theme {
    agra().with_shape(Shape::new().type_scale(scale)).unwrap()
}

fn steps() -> TypeScale {
    TypeScale::new()
        .small(TextStyle::px(14).line(1.4).weight(500).tracking(0.01))
        .caption(TextStyle::px(11).line(1.3).weight(600).face(Face::Mono))
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn a_theme_writes_the_two_steps_beside_the_others() {
    let css = shaped(steps()).css().unwrap();
    for property in [
        "--text-small-size:14px",
        "--text-small-line:1.4",
        "--text-small-weight:500",
        "--text-small-tracking:0.01em",
        "--text-caption-size:11px",
        "--text-caption-line:1.3",
        "--text-caption-weight:600",
        "--text-caption-face:var(--font-mono)",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    assert!(!css.contains("--text-small-face"), "{css}");
}

#[test]
fn a_badge_takes_the_caption_and_a_breadcrumb_the_small_step() {
    let css = shaped(steps()).css().unwrap();
    for property in [
        "--text-badge-size:11px",
        "--text-badge-line:1.3",
        "--text-badge-weight:600",
        "--text-badge-face:var(--font-mono)",
        "--text-breadcrumb-size:14px",
        "--text-breadcrumb-line:1.4",
        "--text-breadcrumb-tracking:0.01em",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    // A badge has no tracking in the caption, so the toolkit's stays; a breadcrumb's weight is
    // its current page's, which the small step does not set.
    assert!(!css.contains("--text-badge-tracking"), "{css}");
    assert!(!css.contains("--text-breadcrumb-weight"), "{css}");
    assert!(!css.contains("--text-breadcrumb-face"), "{css}");
}

#[test]
fn a_step_of_the_parts_own_keeps_what_it_sets() {
    let own = steps()
        .badge(TextStyle::px(12).weight(500))
        .breadcrumb(TextStyle::px(15).weight(600));
    let css = shaped(own).css().unwrap();
    assert!(css.contains("--text-badge-size:12px"), "{css}");
    assert!(!css.contains("--text-badge-size:11px"), "{css}");
    assert!(css.contains("--text-badge-weight:500"), "{css}");
    // What the badge leaves unset it takes from the caption.
    assert!(css.contains("--text-badge-line:1.3"), "{css}");
    assert!(css.contains("--text-breadcrumb-size:15px"), "{css}");
    assert!(!css.contains("--text-breadcrumb-size:14px"), "{css}");
    assert!(css.contains("--text-breadcrumb-weight:600"), "{css}");
    assert!(css.contains("--text-breadcrumb-line:1.4"), "{css}");
}

#[test]
fn a_theme_that_sets_neither_writes_neither() {
    let css = shaped(TypeScale::new().h1(TextStyle::px(24)))
        .css()
        .unwrap();
    for name in [
        "text-small",
        "text-caption",
        "text-badge",
        "text-breadcrumb",
    ] {
        assert!(!css.contains(name), "{name}: {css}");
    }
    assert!(!agra().css().unwrap().contains("text-small"));
}

#[test]
fn a_part_drawn_in_another_theme_loses_what_the_parts_took_from_a_step() {
    let css = shaped(steps()).css().unwrap();
    let reset = css
        .lines()
        .find(|line| line.contains(":initial"))
        .expect("the reset block");
    for name in [
        "text-small-size",
        "text-caption-size",
        "text-badge-size",
        "text-breadcrumb-size",
    ] {
        assert!(
            reset.contains(&format!("--{name}:initial")),
            "{name}: {reset}"
        );
    }
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_both_steps() {
    let theme = shaped(steps());
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.css().unwrap(), theme.css().unwrap());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    assert!(
        rust.contains(".small(TextStyle::px(14).line(1.4).weight(500).tracking(0.01))"),
        "{rust}"
    );
    assert!(
        rust.contains(".caption(TextStyle::px(11).line(1.3).weight(600).face(Face::Mono))"),
        "{rust}"
    );
}

#[test]
fn the_help_and_error_lines_read_the_small_step_with_the_toolkits_13_px_behind_it() {
    let sheet = source("styles/10-controls.css");
    let rule = sheet
        .lines()
        .find(|line| line.starts_with("[data-slot=field-description],[data-slot=field-error]{"))
        .expect("the shared rule of the two lines");
    for read in [
        "font-size:var(--text-small-size,13px)",
        "font-weight:var(--text-small-weight)",
        "line-height:var(--text-small-line)",
        "letter-spacing:var(--text-small-tracking)",
        "font-family:var(--text-small-face)",
    ] {
        assert!(rule.contains(read), "{read}: {rule}");
    }
    // The colours stay each line's own.
    assert!(sheet.contains("[data-slot=field-description]{color:var(--fg-3)}"));
    assert!(sheet.contains("[data-slot=field-error]{color:var(--danger)}"));
}

#[test]
fn a_step_out_of_range_is_refused_by_name() {
    let refused = agra().with_shape(
        Shape::new().type_scale(
            TypeScale::new()
                .small(TextStyle::px(9))
                .caption(TextStyle::px(80)),
        ),
    );
    let text = format!("{:?}", refused.unwrap_err());
    assert!(text.contains("text-small-size"), "{text}");
    assert!(text.contains("text-caption-size"), "{text}");
}
