//! A badge with a size: `Badge::size` draws the small step as the compact badge is drawn and a
//! large pill for a record's title, each read from the theme with the toolkit's own value behind
//! it. A badge with no size draws what it drew, and a theme that sets none writes none.

use navree_ui::theme::{Shape, Sizes, TextStyle, Theme, ThemeId, TypeScale};
use navree_ui::{Badge, Size, View, icons, render};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn shaped() -> Theme {
    agra()
        .with_shape(
            Shape::new()
                .type_scale(
                    TypeScale::new()
                        .badge_lg(TextStyle::px(13).line(1.2).weight(600).tracking(0.02)),
                )
                .sizes(
                    Sizes::new()
                        .badge_height_lg(26)
                        .badge_padding_x_lg(12)
                        .badge_gap_lg(8)
                        .badge_padding_start_lg(10),
                ),
        )
        .unwrap()
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

fn html(badge: Badge) -> String {
    render(&badge.into())
}

#[test]
fn a_badge_with_no_size_draws_what_it_drew() {
    assert_eq!(
        html(Badge::new("Internal")),
        r#"<span data-slot="badge">Internal</span>"#
    );
    // The default step writes nothing, as a button's does.
    assert_eq!(
        html(Badge::new("Internal").size(Size::Md)),
        r#"<span data-slot="badge">Internal</span>"#
    );
    let full = html(
        Badge::new("Paid")
            .tone(navree_ui::Tone::Success)
            .dot()
            .icon(icons::CHECK),
    );
    assert!(
        !full.contains("data-size") && !full.contains("data-lead"),
        "{full}"
    );
    let outcome = html(Badge::outcome("Paid", true));
    assert!(
        !outcome.contains("data-size") && !outcome.contains("data-lead"),
        "{outcome}"
    );
}

#[test]
fn the_small_and_the_large_step_write_their_size() {
    assert_eq!(
        html(Badge::new("Hot").size(Size::Sm)),
        r#"<span data-slot="badge" data-size="sm">Hot</span>"#
    );
    // A badge has no step below the small one: the extra small draws it.
    assert_eq!(
        html(Badge::new("Hot").size(Size::Xs)),
        html(Badge::new("Hot").size(Size::Sm))
    );
    assert_eq!(
        html(Badge::new("Hot").size(Size::Lg)),
        r#"<span data-slot="badge" data-size="lg">Hot</span>"#
    );
}

#[test]
fn a_large_badge_led_by_a_dot_or_an_icon_says_so() {
    let led = [
        Badge::new("Paid").size(Size::Lg).dot(),
        Badge::new("Paid").size(Size::Lg).icon(icons::CHECK),
        Badge::outcome("Paid", true).size(Size::Lg),
    ];
    for badge in led {
        let text = html(badge);
        assert!(text.contains(r#"data-size="lg" data-lead"#), "{text}");
    }
    // An icon after the words, no mark, or another step: nothing leads.
    let not_led = [
        Badge::new("Paid").size(Size::Lg).icon_end(icons::CHECK),
        Badge::new("Paid").size(Size::Lg),
        Badge::new("Paid").size(Size::Sm).dot(),
        Badge::new("Paid").dot(),
    ];
    for badge in not_led {
        let text = html(badge);
        assert!(!text.contains("data-lead"), "{text}");
    }
}

#[test]
fn the_last_size_set_is_the_one_drawn() {
    let plain = html(Badge::new("Hot"));
    assert_eq!(html(Badge::new("Hot").compact().size(Size::Md)), plain);
    assert_eq!(
        html(Badge::new("Hot").size(Size::Lg).compact()),
        r#"<span data-slot="badge" data-size="compact">Hot</span>"#
    );
    let large = html(Badge::new("Hot").compact().size(Size::Lg));
    assert_eq!(large.matches("data-size").count(), 1, "{large}");
    assert!(large.contains(r#"data-size="lg""#), "{large}");
}

#[test]
fn a_badge_in_a_step_links_the_looks_sheet_and_the_default_does_not() {
    let linked = |badge: Badge| View::new("x").body(badge).to_html();
    assert!(!linked(Badge::new("Hot")).contains("looks-"));
    assert!(!linked(Badge::new("Hot").size(Size::Md)).contains("looks-"));
    assert!(linked(Badge::new("Hot").size(Size::Sm)).contains("looks-"));
    assert!(linked(Badge::new("Hot").size(Size::Lg)).contains("looks-"));
}

#[test]
fn a_theme_writes_each_value_as_a_custom_property() {
    let css = shaped().css().unwrap();
    for property in [
        "--badge-h-lg:26px",
        "--badge-px-lg:12px",
        "--badge-gap-lg:8px",
        "--badge-ps-lg:10px",
        "--text-badge-lg-size:13px",
        "--text-badge-lg-line:1.2",
        "--text-badge-lg-weight:600",
        "--text-badge-lg-tracking:0.02em",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    // The ordinary and the compact badge are left as they were.
    for other in [
        "--badge-h:",
        "--badge-px:",
        "--badge-compact",
        "--text-badge-size",
    ] {
        assert!(!css.contains(other), "{other}: {css}");
    }
}

#[test]
fn a_theme_that_sets_none_writes_none() {
    for name in [
        "badge-h-lg",
        "badge-px-lg",
        "badge-gap-lg",
        "badge-ps-lg",
        "text-badge-lg",
    ] {
        assert!(!agra().css().unwrap().contains(name), "{name}");
    }
    // The ordinary badge's values do not reach the large one: it has its own.
    let ordinary = agra()
        .with_shape(
            Shape::new()
                .type_scale(TypeScale::new().badge(TextStyle::px(13)))
                .sizes(Sizes::new().badge_height(22).badge_padding_x(8)),
        )
        .unwrap()
        .css()
        .unwrap();
    for name in [
        "badge-h-lg",
        "badge-px-lg",
        "badge-gap-lg",
        "badge-ps-lg",
        "text-badge-lg",
    ] {
        assert!(!ordinary.contains(name), "{name}: {ordinary}");
    }
    // Its short form has no group of sizes or of text steps at all.
    let plain = agra();
    let groups: Vec<&str> = plain.short_form().split('-').skip(6).collect();
    assert!(
        groups.iter().all(|group| !group.starts_with(['a', 'x'])),
        "{groups:?}"
    );
}

#[test]
fn a_part_drawn_in_another_theme_loses_the_values() {
    let css = shaped().css().unwrap();
    let reset = css
        .lines()
        .find(|line| line.contains(":initial"))
        .expect("the reset block");
    for name in [
        "badge-h-lg",
        "badge-px-lg",
        "badge-gap-lg",
        "badge-ps-lg",
        "text-badge-lg-size",
    ] {
        assert!(
            reset.contains(&format!("--{name}:initial")),
            "{name}: {reset}"
        );
    }
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_them() {
    let theme = shaped();
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.short_form(), theme.short_form());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let json = theme.to_json();
    for key in [
        "badge-h-lg",
        "badge-px-lg",
        "badge-gap-lg",
        "badge-ps-lg",
        "text-badge-lg-size",
    ] {
        assert!(json.contains(key), "{key}: {json}");
    }
    let rust = theme.to_rust("navree::ui");
    for call in [
        ".badge_height_lg(26)",
        ".badge_padding_x_lg(12)",
        ".badge_gap_lg(8)",
        ".badge_padding_start_lg(10)",
        ".badge_lg(TextStyle::px(13)",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
}

#[test]
fn the_values_each_stand_alone_in_the_short_form() {
    // One value set, none of its neighbours: each key reads back as itself.
    let sizes = [
        Sizes::new().badge_height_lg(30),
        Sizes::new().badge_padding_x_lg(3),
        Sizes::new().badge_gap_lg(0),
        Sizes::new().badge_padding_start_lg(16),
    ];
    for one in sizes {
        let theme = agra().with_shape(Shape::new().sizes(one)).unwrap();
        let back = Theme::from_short_form(theme.short_form()).unwrap();
        assert_eq!(back.shape(), theme.shape(), "{}", theme.short_form());
    }
    let text = agra()
        .with_shape(Shape::new().type_scale(TypeScale::new().badge_lg(TextStyle::px(11))))
        .unwrap();
    let back = Theme::from_short_form(text.short_form()).unwrap();
    assert_eq!(back.shape(), text.shape());
    assert_eq!(back.css().unwrap(), text.css().unwrap());
}

#[test]
fn values_out_of_range_are_refused_by_name() {
    let refused = agra().with_shape(
        Shape::new().sizes(
            Sizes::new()
                .badge_height_lg(41)
                .badge_padding_x_lg(17)
                .badge_gap_lg(17)
                .badge_padding_start_lg(17),
        ),
    );
    let text = format!("{:?}", refused.unwrap_err());
    for name in ["badge-h-lg", "badge-px-lg", "badge-gap-lg", "badge-ps-lg"] {
        assert!(text.contains(name), "{name}: {text}");
    }
    let low = agra().with_shape(Shape::new().sizes(Sizes::new().badge_height_lg(13)));
    assert!(format!("{:?}", low.unwrap_err()).contains("badge-h-lg"));
}

#[test]
fn the_sheet_reads_the_values_with_the_toolkits_own_behind_them() {
    let looks = source("styles/39-looks.css");
    // The compact step is as it was, and the small step is drawn the same.
    assert!(looks.contains("[data-slot=badge][data-size=compact]{height:var(--badge-compact-h,1.125rem);padding:0 var(--badge-compact-px,.3125rem);font-size:11px}"));
    assert!(looks.contains("[data-slot=badge][data-size=sm]{height:var(--badge-compact-h,1.125rem);padding:0 var(--badge-compact-px,.3125rem);font-size:11px}"));
    // The large step: 24 px high, 10 px at the ends, 6 px between, 12 px text on a 16 px line,
    // and 8 px at the start when a dot or an icon leads.
    for read in [
        "[data-slot=badge][data-size=lg]{gap:var(--badge-gap-lg,.375rem);height:var(--badge-h-lg,1.5rem);padding:0 var(--badge-px-lg,.625rem);",
        "font-size:var(--text-badge-lg-size,var(--text-badge-size,12px));",
        "font-weight:var(--text-badge-lg-weight,var(--text-badge-weight,500));",
        "line-height:var(--text-badge-lg-line,1rem);",
        "letter-spacing:var(--text-badge-lg-tracking,var(--text-badge-tracking));",
        "font-family:var(--text-badge-lg-face,var(--text-badge-face));",
        "&[data-lead]{padding-inline-start:var(--badge-ps-lg,.5rem)}",
    ] {
        assert!(looks.contains(read), "{read}");
    }
    // The sheet every page loads is untouched: the badge as drawn with no size.
    let display = source("styles/20-display.css");
    assert!(display.contains("[data-slot=badge]{display:inline-flex;align-items:center;gap:.25rem;height:var(--badge-h,1.25rem);padding:0 var(--badge-px,.375rem);"));
    assert!(!display.contains("badge-h-lg"));
}
