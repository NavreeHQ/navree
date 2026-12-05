//! End-to-end checks for the theme's sizes, corners, type steps, shadows and looks:
//! a theme that sets every new value writes every property into its stylesheet, links it
//! on a rendered page, round-trips across short form, JSON and Rust export, and every
//! look and stylesheet rule reads what it writes; a theme that sets none writes exactly
//! what it did before.

use navree_ui::theme::{
    Appearance, ButtonFocusLook, CardLook, CardSizes, ChipSizes, Corner, Corners, Elevation,
    EmptyLook, EmptySizes, Face, FactLabelLook, FieldFocusLook, FieldSizes, GroupLabelLook,
    ImportError, Looks, Mode, NavCurrentLook, Rgb, Shadow, Shadows, Shape, SidebarCountLook,
    SidebarSizes, Sizes, TextStyle, Theme, ThemeId, ToastActionLook, ToastLook, TopbarSizes,
    TypeScale,
};
use navree_ui::{
    Button, Card, Empty, FactCard, Input, InputGroup, NavGroup, NavItem, Shell, Stat, Textarea,
    View, icons,
};

fn agra(theme: &Theme) -> Theme {
    theme.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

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

fn full_new_shape() -> Shape {
    let step = TextStyle::px(15)
        .line(1.3)
        .weight(600)
        .tracking(0.01)
        .face(Face::Mono);
    Shape::new()
        .corners(
            Corners::new()
                .toast(Corner::Px(12))
                .chip(Corner::Pill)
                .count(Corner::Px(8))
                .empty_media(Corner::Px(14)),
        )
        .type_scale(
            TypeScale::new()
                .record_title(step)
                .toned(step)
                .required(step)
                .placeholder(step)
                .nav_current(step)
                .sidebar_count(step)
                .chip(step)
                .chip_count(step)
                .inline_link(step)
                .toast_action(step)
                .detail_key(step)
                .detail_value(step)
                .touch_input(step),
        )
        .sizes(
            Sizes::new()
                .sidebar(
                    SidebarSizes::new()
                        .rail_width(56)
                        .count_height(18)
                        .rule_dot(2)
                        .rule_gap(6),
                )
                .fields(
                    FieldSizes::new()
                        .label_gap(8)
                        .textarea_min_height(96)
                        .touch_height(44),
                )
                .topbar(TopbarSizes::new().phone_height(52))
                .cards(CardSizes::new().record_padding_y(16).record_padding_x(20))
                .empty(EmptySizes::new().padding_y(40).padding_x(28).media(48))
                .chips(
                    ChipSizes::new()
                        .height(28)
                        .padding_start(10)
                        .padding_end(12)
                        .gap(6),
                )
                .focus_ring_gap(3)
                .focus_ring_width(2)
                .focus_halo(4)
                .stack_gap(16)
                .stack_inner_gap(4),
        )
        .shadows(
            Shadows::new()
                .raised(Shadow::new().layer(0, 1, 2, 0, (Rgb::BLACK, 8), (Rgb::BLACK, 40)))
                .floating(
                    Shadow::new()
                        .layer(0, 2, 4, 0, (Rgb::BLACK, 6), (Rgb::BLACK, 30))
                        .layer(0, 16, 40, -16, (Rgb::BLACK, 14), (Rgb::BLACK, 55)),
                )
                .card(Shadow::new().layer(0, 1, 3, 0, (Rgb::BLACK, 5), (Rgb::BLACK, 35))),
        )
        .looks(
            Looks::new()
                .button_focus(ButtonFocusLook::Ring)
                .field_focus(FieldFocusLook::Halo)
                .cards(CardLook::Raised)
                .toast(ToastLook::Floating)
                .toast_action(ToastActionLook::Link)
                .empty(EmptyLook::Plain)
                .group_label(GroupLabelLook::Dotted)
                .sidebar_count(SidebarCountLook::Chip)
                .nav_current(NavCurrentLook::Flat)
                .fact_label(FactLabelLook::AsWritten),
        )
}

#[test]
fn a_page_with_every_new_shape_value_has_each_property_in_its_sheet() {
    let theme = agra(&Theme::NAVREE).with_shape(full_new_shape()).unwrap();
    let sheet_url = theme.stylesheet().expect("custom theme stylesheet URL");
    let html = Shell::new("Agra")
        .appearance(Appearance::new(theme.clone(), Mode::Light))
        .group(
            NavGroup::new("Work").item(
                NavItem::new("Deals", "/deals")
                    .icon(icons::HANDSHAKE)
                    .count("12"),
            ),
        )
        .page("Deals", "/deals")
        .actions(Button::primary("New"))
        .body((Card::titled("Summary").body((
            Stat::new("Open", "12"),
            FactCard::new("Owner", "Anu"),
            InputGroup::new(Input::text("q")),
            Textarea::new("notes"),
            Empty::new("Nothing yet").icon(icons::INBOX),
        )),))
        .to_view()
        .to_html();
    assert!(
        html.contains(&format!(r#"href="{sheet_url}""#)),
        "page links the custom theme sheet"
    );
    assert!(
        html.contains(&format!(r#"data-theme="{}""#, theme.key())),
        "page scopes to the custom theme key"
    );

    let css = theme.css().unwrap();
    for expected in [
        // New corners
        "--radius-toast:12px",
        "--radius-chip:999px",
        "--radius-count:8px",
        "--radius-empty-media:14px",
        // New type steps (all 13)
        "--text-record-title-size:15px",
        "--text-toned-weight:600",
        "--text-required-weight:600",
        "--text-placeholder-weight:600",
        "--text-nav-current-weight:600",
        "--text-sidebar-count-size:15px",
        "--text-chip-size:15px",
        "--text-chip-count-weight:600",
        "--text-inline-link-size:15px",
        "--text-toast-action-size:15px",
        "--text-detail-key-size:15px",
        "--text-detail-value-size:15px",
        "--text-touch-input-size:15px",
        // New sizes (all 22)
        "--sidebar-w-icon:56px",
        "--sidebar-count-h:18px",
        "--sidebar-rule-dot:2px",
        "--sidebar-rule-gap:6px",
        "--field-gap:8px",
        "--textarea-min-h:96px",
        "--field-touch-h:44px",
        "--topbar-h-phone:52px",
        "--focus-ring-gap:3px",
        "--focus-ring-w:2px",
        "--focus-halo-w:4px",
        "--record-py:16px",
        "--record-px:20px",
        "--empty-py:40px",
        "--empty-px:28px",
        "--empty-media-size:48px",
        "--chip-h:28px",
        "--chip-ps:10px",
        "--chip-pe:12px",
        "--chip-gap:6px",
        "--kv-stack-gap:16px",
        "--kv-stack-inner:4px",
        // Shadows
        "--shadow-raised:0 1px 2px light-dark(rgb(0 0 0/8%),rgb(0 0 0/40%))",
        "--shadow-floating:0 2px 4px light-dark(rgb(0 0 0/6%),rgb(0 0 0/30%)),0 16px 40px -16px light-dark(rgb(0 0 0/14%),rgb(0 0 0/55%))",
        "--shadow-card:0 1px 3px light-dark(rgb(0 0 0/5%),rgb(0 0 0/35%))",
        // Looks
        "--btn-focus-outline:none",
        "--btn-focus-shadow:0 0 0 var(--focus-ring-gap,2px) var(--card,var(--ink-1)),0 0 0 calc(var(--focus-ring-gap,2px) + var(--focus-ring-w,2px)) var(--ring)",
        "--field-focus-outline:none",
        "--field-focus-border:var(--ring)",
        "--field-focus-shadow:0 0 0 var(--focus-halo-w,3px) var(--focus-halo,color-mix(in oklab,var(--ring) 25%,transparent))",
        "--field-invalid-focus-shadow:0 0 0 var(--focus-halo-w,3px) var(--invalid-ring,color-mix(in oklab,var(--invalid-line,var(--danger)) 25%,transparent))",
        "--card-shadow:var(--shadow-card,var(--shadow-raised))",
        "--toast-shadow:var(--shadow-floating)",
        "--toast-action-fg:var(--link,var(--fg))",
        "--empty-border:0",
        "--nav-rule-content:\"\"",
        "--nav-rule-bg:repeating-linear-gradient(",
        "--nav-count-display:inline-flex",
        "--nav-current-shadow:none",
        "--fact-label-case:none",
    ] {
        assert!(css.contains(expected), "missing {expected} in:\n{css}");
    }

    // `--sidebar-w-icon` is written in the token layer, so a nested `[data-theme]` resets from
    // there instead of `initial`.
    let reset = css.lines().next().unwrap();
    assert!(reset.contains("--field-touch-h:initial"), "{reset}");
    assert!(reset.contains("--shadow-card:initial"), "{reset}");
    assert!(reset.contains("--card-shadow:initial"), "{reset}");
    assert!(!reset.contains("--sidebar-w-icon:initial"), "{reset}");

    // Round trips across short form, JSON and Rust export.
    let from_form = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(from_form.shape(), theme.shape());
    assert_eq!(from_form.css().unwrap(), css);

    let from_json = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(from_json.shape(), theme.shape());

    let rust = theme.to_rust("navree::ui");
    assert!(rust.contains(".shadows("), "{rust}");
    assert!(rust.contains(".looks("), "{rust}");
    assert!(rust.contains("EmptySizes"), "{rust}");
    assert!(rust.contains("ChipSizes"), "{rust}");
}

#[test]
fn a_theme_setting_nothing_new_writes_identically_to_a_plain_theme() {
    let plain = agra(&Theme::NAVREE);
    let explicit_default = agra(&Theme::NAVREE)
        .with_shape(
            Shape::new()
                .corners(Corners::new())
                .type_scale(TypeScale::new())
                .sizes(Sizes::new())
                .elevation(Elevation::Flat)
                .shadows(Shadows::new())
                .looks(Looks::new()),
        )
        .unwrap();
    assert_eq!(explicit_default.short_form(), plain.short_form());
    assert_eq!(explicit_default.key(), plain.key());
    assert_eq!(explicit_default.css(), plain.css());
    assert_eq!(explicit_default.to_json(), plain.to_json());
    assert_eq!(
        explicit_default.to_rust("navree::ui"),
        plain.to_rust("navree::ui")
    );
    let css = explicit_default.css().unwrap();
    for absent in [
        "--shadow-",
        "--btn-focus-",
        "--field-focus-",
        "--card-shadow",
        "--toast-shadow",
        "--toast-action-",
        "--empty-border",
        "--nav-rule-",
        "--nav-count-",
        "--nav-current-shadow",
        "--fact-label-case",
        "--sidebar-w-icon",
    ] {
        assert!(!css.contains(absent), "unexpected {absent} in:\n{css}");
    }
    let html_plain = View::new("x")
        .appearance(Appearance::new(plain, Mode::Dark))
        .to_html();
    let html_default = View::new("x")
        .appearance(Appearance::new(explicit_default, Mode::Dark))
        .to_html();
    assert_eq!(html_default, html_plain);
}

#[test]
fn every_alternate_look_variant_writes_its_properties_and_round_trips() {
    let theme = agra(&Theme::NAVREE)
        .with_shape(
            Shape::new().looks(
                Looks::new()
                    .button_focus(ButtonFocusLook::Halo)
                    .field_focus(FieldFocusLook::Ring)
                    .group_label(GroupLabelLook::Rule),
            ),
        )
        .unwrap();
    let css = theme.css().unwrap();
    assert!(
        css.contains(
            "--btn-focus-shadow:0 0 0 var(--focus-halo-w,3px) var(--focus-halo,color-mix(in oklab,var(--ring) 25%,transparent))"
        ),
        "{css}"
    );
    assert!(
        css.contains(
            "--field-focus-shadow:0 0 0 var(--focus-ring-gap,2px) var(--card,var(--ink-1)),0 0 0 calc(var(--focus-ring-gap,2px) + var(--focus-ring-w,2px)) var(--ring)"
        ),
        "{css}"
    );
    assert!(css.contains("--nav-rule-content:\"\""), "{css}");
    assert!(!css.contains("repeating-linear-gradient"), "{css}");
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
}

#[test]
fn stylesheets_read_the_new_tokens_and_clear_inner_input_box_shadows() {
    let css = sources();
    for needle in [
        "var(--btn-focus-outline,2px solid var(--ring))",
        "box-shadow:var(--btn-focus-shadow)",
        "var(--field-focus-outline,2px solid var(--ring))",
        "box-shadow:var(--field-focus-shadow)",
        "var(--field-invalid-focus-shadow,var(--field-focus-shadow,none))",
        "var(--field-focus-line,",
        "var(--invalid-ring,var(--ring))",
        "gap:var(--field-gap,.375rem)",
        "min-height:var(--textarea-min-h,4.5rem)",
        "height:var(--field-touch-h,var(--field-md,2rem))",
        "var(--text-touch-input-size,16px)",
        "height:var(--topbar-h-phone,var(--topbar-h))",
        "border-radius:var(--radius-toast,var(--radius-lg))",
        "background:var(--toast,var(--ink-2))",
        "box-shadow:var(--toast-shadow)",
        "color:var(--toast-action-fg,var(--fg))",
        "var(--text-toast-action-size,",
        "padding:var(--empty-py,2rem) var(--empty-px,1.5rem)",
        "border:var(--empty-border,1px dashed var(--line-2))",
        "width:var(--empty-media-size,2rem)",
        "width:var(--empty-media-size,2.5rem)",
        "border-radius:var(--radius-empty-media,var(--radius))",
        "background:var(--empty-media,var(--ink-2))",
        "color:var(--empty-media-fg,var(--fg))",
        "var(--empty-media-line,transparent)",
        "box-shadow:var(--card-shadow)",
        "box-shadow:var(--shadow-card,var(--shadow-raised))",
        "text-transform:var(--fact-label-case,uppercase)",
        "var(--sidebar-w-icon)",
        "var(--sidebar-line,var(--line))",
        "var(--nav-label,var(--nav-label-c))",
        "var(--nav-rule,var(--line-2))",
        "var(--nav-rule-content,none)",
        "var(--nav-current,var(--ink-3))",
        "var(--text-nav-current-weight,500)",
        "var(--nav-current-shadow,var(--shadow-raised))",
        "var(--nav-count-fg,var(--nav-count-c))",
        "var(--text-sidebar-count-size,12px)",
        // Section 9 fix: inner inputs clear box-shadow as well as outline on focus
        "&:focus{outline:0;box-shadow:none}",
        "&:focus,&:focus-visible{outline:0;box-shadow:none}",
    ] {
        assert!(css.contains(needle), "stylesheet missing {needle}");
    }
}

#[test]
fn out_of_range_values_are_refused() {
    let bad = Shape::new().shadows(Shadows::new().raised(Shadow::new().layer(
        0,
        1,
        2,
        0,
        (Rgb::BLACK, 105),
        (Rgb::BLACK, 40),
    )));
    assert!(matches!(
        agra(&Theme::NAVREE).with_shape(bad),
        Err(ImportError::Fields(_))
    ));
}
