//! Part colour roles (`Roles::link`, `ButtonRoles`, `FieldRoles`, `TableRoles`, `ShellRoles`,
//! `FeedbackRoles`, `ChipRoles`) and status/category tones (`Hue`, `ToneColours`, `Tones`):
//! a page with a theme setting all of them serves a stylesheet containing every custom property,
//! a page with a theme setting none of them keeps its stylesheet unchanged, every value
//! round-trips, and failing pairs are refused by name.

use http::StatusCode;
use navree_http::HttpModule;
use navree_testing::TestApp;
use navree_ui::theme::{
    Appearance, ButtonRoles, ChipRoles, FeedbackRoles, FieldRoles, Hue, ImportError, Inverse, Mode,
    Rgb, Roles, ShellRoles, TableRoles, Theme, ThemeId, ToneColours, Tones,
};
use navree_ui::{
    Avatar, Badge, BadgeVariant, Button, ButtonVariant, Card, Field, Input, NavGroup, NavItem,
    Shell, Size, StatusDot, Table, TableCell, TableHead, TableRowEl, Text, Tone, UiModule,
    UserMenu, el, icons,
};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn full_roles_and_tones() -> Roles {
    let light_surface = Rgb::hex(0xf7f8f7);
    let dark_surface = Rgb::hex(0x0f1411);
    let light_fg = Rgb::hex(0x0a0e0c);
    let dark_fg = Rgb::hex(0xe9efeb);
    let light_accent = Rgb::hex(0x0b5cad);
    let dark_accent = Rgb::hex(0x93c5fd);
    let light_line = Rgb::hex(0xc8cecb);
    let dark_line = Rgb::hex(0x2a3530);

    let sample_tone = ToneColours::new()
        .fill(Rgb::hex(0xeff6ff), Rgb::hex(0x172554))
        .ink(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
        .dot(Rgb::hex(0x2563eb), Rgb::hex(0x60a5fa))
        .text(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd));

    let mut tones = Tones::new();
    for hue in Hue::ALL {
        tones = tones.hue(hue, sample_tone);
    }
    tones = tones
        .info(Hue::Cyan)
        .success(Hue::Blue)
        .warning(Hue::Orange)
        .danger(Hue::Pink)
        .neutral(Hue::Gray);

    Roles::new()
        .card(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
        .field(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
        .nav_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
        .nav_text_current(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
        .link(light_accent, dark_accent)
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
                .empty_media_line(light_line, dark_line),
        )
        .chips(
            ChipRoles::new()
                .fill(Rgb::hex(0xffffff), Rgb::hex(0x0f1411))
                .line(light_line, dark_line)
                .text(light_fg, dark_fg)
                .count(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
                .current_fill(Rgb::hex(0xe5e8e6), Rgb::hex(0x16201b))
                .current_line(Rgb::hex(0xaeb6b2), Rgb::hex(0x3a4741))
                .current_count(light_accent, dark_accent),
        )
        .tones(tones)
}

fn render_page(theme: Theme) -> String {
    Shell::new("Agra")
        .appearance(Appearance::new(theme, Mode::Light))
        .group(NavGroup::new("Sales").item(NavItem::new("Deals", "/deals").icon(icons::HANDSHAKE)))
        .user(UserMenu::new("Anu", "anu@example.com").action("Sign out", "/sign-out"))
        .page("Deals", "/deals")
        .actions((
            Button::primary("New deal"),
            Button::new("Secondary"),
            Button::new("Outline").variant(ButtonVariant::Outline),
            Button::new("Delete").variant(ButtonVariant::Destructive),
            Button::new("Learn more")
                .variant(ButtonVariant::Link)
                .size(Size::Sm),
        ))
        .body((
            Card::titled("Controls")
                .body((
                    Field::new("Name", Input::text("name").placeholder("Deal name")).required(),
                    Input::text("bad").invalid(true),
                    Input::text("ro").readonly(),
                    Input::text("off").disabled(true),
                    Badge::new("Neutral"),
                    Badge::new("Won").variant(BadgeVariant::Success),
                    Badge::new("Pending").variant(BadgeVariant::Warning),
                    Badge::new("Lost").variant(BadgeVariant::Danger),
                ))
                .body((
                    Badge::new("Blue").tone(Tone::named("blue")).dot(),
                    Badge::new("Green").tone(Tone::named("green")),
                    Badge::new("Yellow").tone(Tone::named("yellow")),
                    Badge::new("Orange").tone(Tone::named("orange")),
                    Badge::new("Red").tone(Tone::named("red")),
                    Badge::new("Pink").tone(Tone::named("pink")),
                    Badge::new("Purple").tone(Tone::named("purple")),
                    Badge::new("Gray").tone(Tone::named("gray")),
                ))
                .body((
                    StatusDot::new("Live").tone(Tone::named("green")),
                    Text::new("Overdue").tone(Tone::Danger),
                    Avatar::initials("Agra").solid_in(Tone::named("blue")),
                )),
            Table::new()
                .head((TableHead::new("Deal"), TableHead::new("Stage")))
                .rows(TableRowEl::new((
                    TableCell::new(el("a").attr("href", "/deals/1").child("Acme")),
                    TableCell::new(Badge::new("Active").tone(Tone::Info)),
                ))),
        ))
        .to_view()
        .to_html()
}

const ALL_NEW_PROPERTIES: &[&str] = &[
    // Plain role
    "link",
    // Buttons (17)
    "button",
    "button-line",
    "button-fg",
    "button-hover",
    "button-hover-line",
    "button-active",
    "button-active-line",
    "button-active-fg",
    "primary-hover",
    "primary-active",
    "outline-line",
    "outline",
    "outline-fg",
    "outline-hover",
    "destructive",
    "destructive-fg",
    "destructive-hover",
    // Fields (10 + disabled opacity)
    "placeholder",
    "field-required",
    "field-focus-line",
    "focus-halo",
    "invalid-line",
    "invalid-ring",
    "field-readonly",
    "field-disabled",
    "field-disabled-line",
    "field-disabled-fg",
    "field-disabled-opacity",
    // Tables (2)
    "table-head",
    "table-head-fg",
    // Shell (7)
    "sidebar-line",
    "nav-label",
    "nav-rule",
    "nav-current",
    "nav-count",
    "nav-count-fg",
    "record-line",
    // Feedback (4)
    "toast",
    "empty-media",
    "empty-media-fg",
    "empty-media-line",
    // Chips (7)
    "chip",
    "chip-line",
    "chip-fg",
    "chip-count",
    "chip-current",
    "chip-current-line",
    "chip-current-count",
    // Tones: hues, statuses and neutral
    "tone-blue-fill",
    "tone-blue-ink",
    "tone-blue-dot",
    "tone-blue-fg",
    "tone-cyan-fill",
    "tone-cyan-ink",
    "tone-cyan-dot",
    "tone-cyan-fg",
    "tone-green-fill",
    "tone-green-ink",
    "tone-green-dot",
    "tone-green-fg",
    "tone-yellow-fill",
    "tone-yellow-ink",
    "tone-yellow-dot",
    "tone-yellow-fg",
    "tone-orange-fill",
    "tone-orange-ink",
    "tone-orange-dot",
    "tone-orange-fg",
    "tone-red-fill",
    "tone-red-ink",
    "tone-red-dot",
    "tone-red-fg",
    "tone-pink-fill",
    "tone-pink-ink",
    "tone-pink-dot",
    "tone-pink-fg",
    "tone-purple-fill",
    "tone-purple-ink",
    "tone-purple-dot",
    "tone-purple-fg",
    "tone-gray-fill",
    "tone-gray-ink",
    "tone-gray-dot",
    "tone-gray-fg",
    "tone-info",
    "tone-info-fill",
    "tone-info-ink",
    "tone-info-dot",
    "tone-info-fg",
    "tone-success",
    "tone-success-fill",
    "tone-success-ink",
    "tone-success-dot",
    "tone-success-fg",
    "tone-warning",
    "tone-warning-fill",
    "tone-warning-ink",
    "tone-warning-dot",
    "tone-warning-fg",
    "tone-danger",
    "tone-danger-fill",
    "tone-danger-ink",
    "tone-danger-dot",
    "tone-danger-fg",
    "tone-neutral-fill",
    "tone-neutral-ink",
];

#[tokio::test]
async fn a_page_with_every_new_role_and_tone_links_a_sheet_carrying_every_property() {
    let theme = agra().with_roles(full_roles_and_tones()).unwrap();
    let html = render_page(theme.clone());
    let url = theme.stylesheet().expect("custom theme has a stylesheet");
    assert!(html.contains(&format!(r#"data-theme="{}""#, theme.key())));
    assert!(html.contains(&url), "page links theme sheet: {url}");

    // The stylesheet route serves the full theme over HTTP with 200 OK.
    let app = TestApp::builder()
        .module(HttpModule::for_root(Default::default()))
        .module(UiModule)
        .build()
        .await;
    let response = app.client().get(&url).send().await;
    assert_eq!(response.status(), StatusCode::OK, "url: {url}");
    let served = response.text();
    let sheet = theme.css().unwrap();
    assert_eq!(served, sheet);
    assert!(sheet.contains(";--field-disabled-opacity:1"), "{sheet}");
    let reset = sheet
        .lines()
        .find(|line| {
            line.starts_with(&format!(
                ":where([data-theme={}] [data-theme]){{",
                theme.key()
            ))
        })
        .expect("nested theme reset block");

    for prop in ALL_NEW_PROPERTIES {
        assert!(
            sheet.contains(&format!(";--{prop}:")),
            "--{prop} missing from sheet"
        );
        assert!(
            reset.contains(&format!("--{prop}:initial")),
            "--{prop} missing from nested reset"
        );
    }
}

#[test]
fn a_page_with_no_new_values_keeps_the_sheet_unchanged() {
    let baseline = agra();
    let empty_roles = agra().with_roles(Roles::new()).unwrap();
    let html = render_page(empty_roles.clone());
    assert!(html.contains(&baseline.stylesheet().unwrap()));
    assert_eq!(empty_roles.css(), baseline.css());
    assert_eq!(empty_roles.short_form(), baseline.short_form());
    assert!(!empty_roles.short_form().contains("-p"));
    assert!(!empty_roles.short_form().contains("-o"));

    let sheet = empty_roles.css().unwrap();
    for prop in ALL_NEW_PROPERTIES {
        assert!(
            !sheet.contains(&format!("--{prop}:")),
            "plain sheet unexpectedly sets --{prop}"
        );
    }
}

#[test]
fn every_new_role_and_tone_round_trips_short_form_json_rust_and_appearance() {
    let theme = agra().with_roles(full_roles_and_tones()).unwrap();

    let from_form = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(from_form.roles(), theme.roles());
    assert_eq!(from_form.short_form(), theme.short_form());

    let appearance = Appearance::new(theme.clone(), Mode::Dark);
    let parsed = Appearance::parse(&appearance.to_value()).unwrap();
    assert_eq!(parsed.mode(), Mode::Dark);
    assert_eq!(parsed.theme().roles(), theme.roles());

    let json = theme.to_json();
    let from_json = Theme::from_json(&json).unwrap();
    assert_eq!(from_json.roles(), theme.roles());
    assert_eq!(from_json.key(), theme.key());

    let rust = theme.to_rust("navree::ui");
    for needle in [
        "ButtonRoles",
        "ChipRoles",
        "FeedbackRoles",
        "FieldRoles",
        "Hue",
        "ShellRoles",
        "TableRoles",
        "ToneColours",
        "Tones",
        ".link(",
        ".buttons(ButtonRoles::new()",
        ".fields(FieldRoles::new()",
        ".tables(TableRoles::new()",
        ".shell(ShellRoles::new()",
        ".feedback(FeedbackRoles::new()",
        ".chips(ChipRoles::new()",
        ".tones(Tones::new()",
    ] {
        assert!(rust.contains(needle), "{needle} missing from Rust:\n{rust}");
    }
}

#[test]
fn button_hover_and_text_roles_cascade_into_active_when_active_is_unset() {
    let theme = agra()
        .with_roles(
            Roles::new().buttons(
                ButtonRoles::new()
                    .text(Rgb::hex(0x0a0e0c), Rgb::hex(0xe9efeb))
                    .hover_fill(Rgb::hex(0xdbe0dd), Rgb::hex(0x1f2d26))
                    .primary_hover(Rgb::hex(0x096835), Rgb::hex(0x5ee08f)),
            ),
        )
        .unwrap();
    let sheet = theme.css().unwrap();
    assert!(
        sheet.contains(";--button-active:var(--button-hover)"),
        "{sheet}"
    );
    assert!(
        sheet.contains(";--button-active-fg:var(--button-fg)"),
        "{sheet}"
    );
    assert!(
        sheet.contains(";--primary-active:var(--primary-hover)"),
        "{sheet}"
    );

    let reset = sheet.lines().next().unwrap();
    for prop in ["button-active", "button-active-fg", "primary-active"] {
        assert!(
            reset.contains(&format!("--{prop}:initial")),
            "{prop}: {reset}"
        );
    }
}

#[test]
fn failing_roles_and_tones_are_refused_by_name_and_blue_nav_with_inverse_passes() {
    let refused = |roles: Roles| match agra().with_roles(roles) {
        Err(ImportError::Fields(fields)) => fields,
        other => panic!("expected refusal, got {other:?}"),
    };

    assert!(
        refused(Roles::new().link(Rgb::hex(0xe5e5e5), Rgb::hex(0x93c5fd)))
            .iter()
            .any(|(at, _)| at == "link")
    );
    assert!(
        refused(
            Roles::new().buttons(ButtonRoles::new().text(Rgb::hex(0xd0d0d0), Rgb::hex(0xe9efeb)))
        )
        .iter()
        .any(|(at, _)| at == "button-fg")
    );
    assert!(
        refused(
            Roles::new()
                .fields(FieldRoles::new().invalid_line(Rgb::hex(0xf0f0f0), Rgb::hex(0xf87171)))
        )
        .iter()
        .any(|(at, _)| at == "invalid-line")
    );
    assert!(
        refused(
            Roles::new()
                .tables(TableRoles::new().head_text(Rgb::hex(0xe5e5e5), Rgb::hex(0xe9efeb)))
        )
        .iter()
        .any(|(at, _)| at == "table-head-fg")
    );
    assert!(
        refused(
            Roles::new()
                .shell(ShellRoles::new().group_label(Rgb::hex(0xe5e5e5), Rgb::hex(0xa9b5ae)))
        )
        .iter()
        .any(|(at, _)| at == "nav-label")
    );
    assert!(
        refused(
            Roles::new()
                .feedback(FeedbackRoles::new().toast_fill(Rgb::hex(0x808080), Rgb::hex(0x111714)))
        )
        .iter()
        .any(|(at, _)| at == "toast")
    );
    assert!(
        refused(
            Roles::new()
                .chips(ChipRoles::new().current_count(Rgb::hex(0xe5e5e5), Rgb::hex(0x93c5fd)))
        )
        .iter()
        .any(|(at, _)| at == "chip-current-count")
    );
    assert!(
        refused(
            Roles::new().tones(
                Tones::new().hue(
                    Hue::Blue,
                    ToneColours::new()
                        .fill(Rgb::hex(0xeff6ff), Rgb::hex(0x172554))
                        .ink(Rgb::hex(0xcbd5e1), Rgb::hex(0x93c5fd)),
                )
            )
        )
        .iter()
        .any(|(at, _)| at == "tone-blue-ink")
    );

    // Dark-blue current nav text in light mode with an inverse surface passes (section 4.2 fix).
    let nav_inverse = agra().with_roles(
        Roles::new()
            .nav_text(Rgb::hex(0x3f4a44), Rgb::hex(0xa9b5ae))
            .nav_text_current(Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd))
            .inverse(
                Inverse::new()
                    .surface(Rgb::hex(0x0a0a0a), Rgb::hex(0xffffff))
                    .raised(Rgb::hex(0x161615), Rgb::hex(0xf2f2f0))
                    .line(Rgb::hex(0x2a2a28), Rgb::hex(0xc4c4bf))
                    .text(Rgb::hex(0xffffff), Rgb::hex(0x0a0a0a))
                    .muted(Rgb::hex(0xb5b5b0), Rgb::hex(0x3d3d3a)),
            ),
    );
    assert!(nav_inverse.is_ok(), "{nav_inverse:?}");
}

#[test]
fn stylesheets_keep_the_link_padding_table_height_and_sixteen_tone_contracts() {
    let controls = include_str!("../styles/10-controls.css");
    let lg_pos = controls.find("&[data-size=lg]").expect("lg button size");
    let link_pos = controls
        .find("&[data-variant=link]")
        .expect("link button variant");
    assert!(
        link_pos > lg_pos,
        "link button must follow size rules so sized link buttons keep padding-inline:0"
    );

    let display = include_str!("../styles/20-display.css");
    for needle in [
        "height:var(--table-head-h,2.5rem)",
        "background:var(--table-head);",
        "color:var(--table-head-fg,var(--fg-2))",
        "height:var(--table-row-h,2.5rem)",
        "color:var(--link,var(--fg))",
        "background:var(--tone-neutral-fill,var(--ink-3))",
        "color:var(--tone-neutral-ink,var(--fg-1))",
    ] {
        assert!(
            display.contains(needle),
            "{needle} missing from 20-display.css"
        );
    }

    let table = include_str!("../styles/25-table.css");
    assert!(table.contains("background:var(--table-head,var(--ink-1))"));
    assert!(table.contains("color:var(--table-head-fg,var(--fg))"));

    let activity = include_str!("../styles/26-activity.css");
    let parts = include_str!("../styles/extra/parts.css");
    for name in [
        "info", "success", "warning", "danger", "blue", "cyan", "green", "yellow", "orange", "red",
        "pink", "rose", "purple", "violet", "gray", "slate",
    ] {
        assert!(
            activity.contains(&format!("[data-tone={name}]")),
            "[data-tone={name}] missing from 26-activity.css"
        );
        assert!(
            parts.contains(&format!("[data-tone={name}]")),
            "solid avatar [data-tone={name}] missing from extra/parts.css"
        );
    }
}
