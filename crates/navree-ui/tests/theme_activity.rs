//! The activity stream's theme parameters: the colour roles of its cards, recording, file rows,
//! labelled lines and composer and the selected chip's check, its sizes, corners and kinds of
//! text. A theme that sets them writes each as a custom property, carries them through the
//! short form, the stored theme and the Rust export, and has its colours checked; a theme
//! that sets none writes what it wrote before.

use navree_ui::theme::{
    ActivityRoles, ActivitySizes, ChipRoles, ComposerRoles, ComposerSizes, Corner, Corners, Rgb,
    Roles, Shape, Sizes, TextStyle, Theme, ThemeId, TypeScale,
};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn shape() -> Shape {
    let step = TextStyle::px(15).line(1.4).weight(600);
    Shape::new()
        .corners(
            Corners::new()
                .activity(Corner::Px(8))
                .activity_inset(Corner::Px(6))
                .composer(Corner::Px(12)),
        )
        .type_scale(
            TypeScale::new()
                .activity(step)
                .activity_title(step)
                .activity_meta(step)
                .activity_time(step)
                .divider(step)
                .composer_kind(step),
        )
        .sizes(
            Sizes::new()
                .activity(
                    ActivitySizes::new()
                        .padding(14)
                        .compact_padding(9)
                        .gap(11)
                        .kind(30)
                        .row_gap(7)
                        .stream_gap(10)
                        .inset_y(9)
                        .inset_x(11)
                        .track_height(5)
                        .file_height(34)
                        .divider_gap(9),
                )
                .composer(
                    ComposerSizes::new()
                        .kind_height(38)
                        .kind_padding_x(9)
                        .text_min_height(70)
                        .padding_y(11)
                        .padding_x(13)
                        .foot_gap(9),
                ),
        )
}

fn roles() -> Roles {
    let fg = (Rgb::hex(0x111827), Rgb::hex(0xf9fafb));
    let muted = (Rgb::hex(0x4b5563), Rgb::hex(0x9ca3af));
    let line = (Rgb::hex(0xd1d5db), Rgb::hex(0x374151));
    let surface = (Rgb::hex(0xffffff), Rgb::hex(0x111827));
    let tint = (Rgb::hex(0xf3f4f6), Rgb::hex(0x1f2937));
    let accent = (Rgb::hex(0x1d4ed8), Rgb::hex(0x93c5fd));
    Roles::new()
        .chips(ChipRoles::new().check(accent.0, accent.1))
        .activity(
            ActivityRoles::new()
                .card_fill(surface.0, surface.1)
                .card_line(line.0, line.1)
                .actor(fg.0, fg.1)
                .text(fg.0, fg.1)
                .meta(muted.0, muted.1)
                .time(muted.0, muted.1)
                .inset_fill(tint.0, tint.1)
                .track(line.0, line.1)
                .track_fill(accent.0, accent.1)
                .files_line(line.0, line.1)
                .file_hover(tint.0, tint.1)
                .play_fill(Rgb::hex(0xdbeafe), Rgb::hex(0x172554))
                .play_text(accent.0, accent.1)
                .divider_line(line.0, line.1)
                .divider_text(muted.0, muted.1),
        )
        .composer(
            ComposerRoles::new()
                .fill(surface.0, surface.1)
                .line(line.0, line.1)
                .kind_text(fg.0, fg.1)
                .kind_icon(muted.0, muted.1)
                .current_mark(accent.0, accent.1)
                .current_text(fg.0, fg.1)
                .locked_text(Rgb::hex(0x9ca3af), Rgb::hex(0x4b5563)),
        )
}

/// The groups a short form writes after the theme's own six parts (version, corners,
/// density, font, dark and light colours), each starting with its tag.
fn extra_groups(form: &str) -> Vec<&str> {
    form.split('-').skip(6).collect()
}

fn theme() -> Theme {
    agra()
        .with_shape(shape())
        .unwrap()
        .with_roles(roles())
        .unwrap()
}

#[test]
fn a_theme_writes_every_activity_value_as_a_custom_property() {
    let css = theme().css().unwrap();
    for property in [
        "--radius-activity:8px",
        "--radius-activity-inset:6px",
        "--radius-composer:12px",
        "--text-activity-size:15px",
        "--text-activity-title-weight:600",
        "--text-activity-meta-size:15px",
        "--text-activity-time-line:1.4",
        "--text-divider-size:15px",
        "--text-composer-kind-size:15px",
        "--activity-pad:14px",
        "--activity-pad-compact:9px",
        "--activity-gap:11px",
        "--activity-kind:30px",
        "--activity-row-gap:7px",
        "--activity-stream-gap:10px",
        "--activity-inset-y:9px",
        "--activity-inset-x:11px",
        "--activity-track-h:5px",
        "--activity-file-h:34px",
        "--divider-gap:9px",
        "--composer-kind-h:38px",
        "--composer-kind-px:9px",
        "--composer-text-min-h:70px",
        "--composer-pad-y:11px",
        "--composer-pad-x:13px",
        "--composer-foot-gap:9px",
        "--chip-check:light-dark(#1d4ed8,#93c5fd)",
        "--activity-card:light-dark(#ffffff,#111827)",
        "--activity-card-line:",
        "--activity-actor:",
        "--activity-text:",
        "--activity-meta:",
        "--activity-time:",
        "--activity-inset:",
        "--activity-track:",
        "--activity-track-fill:",
        "--activity-files-line:",
        "--activity-file-hover:",
        "--activity-play:",
        "--activity-play-fg:",
        "--divider-line:",
        "--divider-fg:",
        "--composer:light-dark(#ffffff,#111827)",
        "--composer-line:",
        "--composer-kind-fg:",
        "--composer-kind-icon:",
        "--composer-kind-current:",
        "--composer-kind-current-fg:",
        "--composer-kind-locked-fg:",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
}

#[test]
fn the_short_form_the_stored_theme_and_the_rust_export_carry_them() {
    let theme = theme();
    let form = theme.short_form();
    let groups = extra_groups(form);
    assert!(groups.iter().any(|group| group.starts_with('x')), "{form}");
    assert!(groups.iter().any(|group| group.starts_with('g')), "{form}");
    let back = Theme::from_short_form(form).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.roles(), theme.roles());
    assert_eq!(back.short_form(), form);
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    assert_eq!(stored.roles(), theme.roles());
    let rust = theme.to_rust("navree::ui");
    for needle in [
        ".activity(Corner::Px(8)).activity_inset(Corner::Px(6)).composer(Corner::Px(12))",
        ".activity(TextStyle::px(15)",
        ".composer_kind(TextStyle::px(15)",
        ".activity(ActivitySizes::new().padding(14).compact_padding(9)",
        ".composer(ComposerSizes::new().kind_height(38)",
        ".activity(ActivityRoles::new()",
        ".composer(ComposerRoles::new()",
        ".check(rgb(0x1d4ed8), rgb(0x93c5fd))",
        "ActivityRoles",
        "ActivitySizes",
        "ComposerRoles",
        "ComposerSizes",
    ] {
        assert!(rust.contains(needle), "{needle} missing from Rust:\n{rust}");
    }
}

#[test]
fn a_theme_that_sets_none_writes_what_it_wrote_before() {
    let css = agra().css().unwrap();
    for stem in [
        "--activity-",
        "--composer",
        "--divider-",
        "--chip-check",
        "--radius-activity",
    ] {
        assert!(!css.contains(stem), "{stem}: {css}");
    }
    let plain = agra();
    let groups = extra_groups(plain.short_form());
    assert!(
        groups.iter().all(|group| !group.starts_with(['g', 'x'])),
        "{groups:?}"
    );
}

#[test]
fn sizes_out_of_range_and_colours_that_do_not_read_are_refused_by_name() {
    let refused = agra().with_shape(
        Shape::new().sizes(Sizes::new().activity(ActivitySizes::new().kind(60).track_height(0))),
    );
    let message = format!("{:?}", refused.err().unwrap());
    assert!(message.contains("activity-kind"), "{message}");
    assert!(message.contains("activity-track-h"), "{message}");

    let pale = Rgb::hex(0xe5e7eb);
    let white = Rgb::hex(0xffffff);
    let refused = agra().with_roles(
        Roles::new()
            .activity(
                ActivityRoles::new()
                    .meta(pale, white)
                    .divider_text(pale, white),
            )
            .composer(ComposerRoles::new().kind_text(pale, white)),
    );
    let message = format!("{:?}", refused.err().unwrap());
    for name in ["activity-meta", "divider-fg", "composer-kind-fg"] {
        assert!(message.contains(name), "{name}: {message}");
    }
    // A locked kind's label is not held to a contrast.
    assert!(
        agra()
            .with_roles(Roles::new().composer(ComposerRoles::new().locked_text(pale, pale)))
            .is_ok()
    );
}
