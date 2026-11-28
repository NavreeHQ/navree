//! An auth layout can take a bar across the full width above it, a form column up to 640 px
//! wide, a panel lined up at its top with a foot pinned to its bottom, and the page's own text in
//! the theme's steps for it. A layout that asks for none is the markup it was.

use navree_ui::theme::{Shape, TextStyle, Theme, ThemeId, TypeScale};
use navree_ui::{AuthLayout, Node, View, el, render};

fn page(layout: AuthLayout) -> String {
    render(&layout.into())
}

fn linked(layout: AuthLayout) -> bool {
    View::new("x")
        .body(Node::from(layout))
        .to_html()
        .contains("/auth-layout-")
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn a_layout_that_asks_for_none_is_the_markup_it_was() {
    let html = page(
        AuthLayout::new(el("form").child("…"))
            .aside(el("p").child("About"))
            .corner(el("span").child("menu")),
    );
    assert_eq!(
        html,
        r#"<div data-slot="auth-layout" data-aside><aside data-slot="auth-aside" aria-label="About"><p>About</p></aside><main data-slot="auth-main" id="main"><div data-slot="auth-corner"><span>menu</span></div><div data-slot="auth-body"><form>…</form></div></main></div>"#
    );
    assert!(!linked(
        AuthLayout::new(el("form").child("…")).aside(el("p").child("About"))
    ));
}

#[test]
fn a_bar_is_the_first_element_and_marks_the_layout() {
    let html = page(
        AuthLayout::new(el("form").child("…"))
            .header(el("span").child("Step 2 of 4"))
            .aside(el("p").child("About")),
    );
    assert!(
        html.starts_with(
            r#"<div data-slot="auth-layout" data-aside data-header><header data-slot="auth-header"><span>Step 2 of 4</span></header><aside"#
        ),
        "{html}"
    );
    assert!(linked(AuthLayout::new(el("form")).header("Bar")));
}

#[test]
fn the_panel_can_line_up_at_its_top_and_carry_a_foot() {
    let html = page(
        AuthLayout::new(el("form").child("…"))
            .aside(el("p").child("About"))
            .aside_end()
            .aside_inset()
            .aside_top()
            .aside_foot(el("small").child("Trusted by teams")),
    );
    assert!(html.contains(r#"data-aside="end inset top""#), "{html}");
    assert!(
        html.contains(r#"<p>About</p><div data-slot="auth-aside-foot"><small>Trusted by teams</small></div></aside>"#),
        "{html}"
    );
    // With no panel, neither is drawn and nothing is linked.
    let alone = AuthLayout::new(el("form")).aside_top().aside_foot("Foot");
    assert!(!page(alone.clone()).contains("auth-aside-foot"));
    assert!(!page(alone.clone()).contains("top"));
    assert!(!linked(alone));
}

#[test]
fn the_form_column_goes_up_to_640_px() {
    let width = |px: u16| page(AuthLayout::new(el("form")).wide_body(px));
    for (asked, kept) in [
        (520, 520),
        (560, 560),
        (640, 640),
        (700, 640),
        (500, 520),
        (540, 520),
        (601, 640),
    ] {
        assert!(
            width(asked).contains(&format!(r#"data-body="{kept}""#)),
            "{asked}: {}",
            width(asked)
        );
    }
    // `body_width` keeps its four widths: the one that asks for more than 480 gets 480, and a
    // layout that never asks for a wide body is the markup it was.
    let old = |px: u16| page(AuthLayout::new(el("form")).body_width(px));
    assert!(old(900).contains(r#"data-body="480""#), "{}", old(900));
    assert!(old(560).contains(r#"data-body="480""#), "{}", old(560));
    assert!(!old(448).contains("data-body"));
    // The last of the two calls counts.
    let last = page(AuthLayout::new(el("form")).wide_body(640).body_width(400));
    assert!(last.contains(r#"data-body="400""#), "{last}");
    let last = page(AuthLayout::new(el("form")).body_width(400).wide_body(560));
    assert!(last.contains(r#"data-body="560""#), "{last}");
    let sheet = source("styles/extra/auth-layout.css");
    for (px, rem) in [(520, "32.5rem"), (560, "35rem"), (640, "40rem")] {
        assert!(
            sheet.contains(&format!(
                r#"[data-body="{px}"] [data-slot=auth-body]{{width:min(100%,{rem})}}"#
            )),
            "{px}"
        );
    }
}

#[test]
fn the_page_text_in_the_themes_steps_is_asked_for_and_links_the_sheet() {
    let html = page(AuthLayout::new(el("form")).type_steps());
    assert!(
        html.starts_with(r#"<div data-slot="auth-layout" data-type>"#),
        "{html}"
    );
    assert!(linked(AuthLayout::new(el("form")).type_steps()));
}

fn agra(scale: TypeScale) -> Theme {
    Theme::NAVREE
        .renamed(ThemeId::parse("agra").unwrap(), "Agra")
        .with_shape(Shape::new().type_scale(scale))
        .unwrap()
}

fn steps() -> TypeScale {
    TypeScale::new()
        .auth_brand(TextStyle::px(20).weight(600).tracking(-0.03))
        .auth_heading(TextStyle::px(32).line(1.1).weight(600))
        .auth_lead(TextStyle::px(15).line(1.6))
        .auth_input(TextStyle::px(15))
        .auth_link(TextStyle::px(13).weight(500))
}

#[test]
fn a_theme_writes_the_five_steps_and_one_that_sets_none_writes_none() {
    let css = agra(steps()).css().unwrap();
    for property in [
        "--text-auth-brand-size:20px",
        "--text-auth-brand-tracking:-0.03em",
        "--text-auth-heading-size:32px",
        "--text-auth-heading-line:1.1",
        "--text-auth-lead-size:15px",
        "--text-auth-lead-line:1.6",
        "--text-auth-input-size:15px",
        "--text-auth-link-weight:500",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    assert!(
        !Theme::NAVREE
            .renamed(ThemeId::parse("agra").unwrap(), "Agra")
            .css()
            .unwrap()
            .contains("text-auth")
    );
    let theme = agra(steps());
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    for call in [
        ".auth_brand(TextStyle::px(20).weight(600).tracking(-0.03))",
        ".auth_heading(TextStyle::px(32).line(1.1).weight(600))",
        ".auth_link(TextStyle::px(13).weight(500))",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
    let refused = Theme::NAVREE
        .renamed(ThemeId::parse("agra").unwrap(), "Agra")
        .with_shape(Shape::new().type_scale(TypeScale::new().auth_heading(TextStyle::px(90))));
    assert!(format!("{:?}", refused.unwrap_err()).contains("text-auth-heading-size"));
}

#[test]
fn the_sheet_reads_each_step_with_the_toolkits_own_style_behind_it() {
    let sheet = source("styles/extra/auth-layout.css");
    for read in [
        "[data-slot=auth-layout][data-type]{",
        "font-size:var(--text-auth-brand-size,var(--text-brand-size,1.0625rem))",
        "font-family:var(--text-auth-brand-face,var(--text-brand-face,var(--font-display)))",
        "font-size:var(--text-auth-heading-size,var(--text-page-title-size,1.25rem))",
        "font-weight:var(--text-auth-heading-weight,var(--text-page-title-weight,600))",
        "font-size:var(--text-auth-lead-size,13px)",
        "font-size:var(--text-auth-input-size,var(--text-input-size,14px))",
        "font-size:var(--text-auth-link-size)",
        "[data-slot=auth-layout][data-aside~=top] > aside{justify-content:flex-start}",
        "[data-slot=auth-aside-foot]{margin-top:auto}",
        "[data-slot=auth-layout][data-header]{grid-template-rows:auto minmax(0,1fr)}",
        "[data-slot=auth-header]{grid-column:1/-1}",
    ] {
        assert!(sheet.contains(read), "{read}");
    }
}
